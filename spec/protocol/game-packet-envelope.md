# Game packet envelope, type ids and shared field formats

Ledger ids: protocol.envelope.001, protocol.ids.001, protocol.fields.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence: capture `cap12` (stock client, 4,222 game packets), capture `probe-login` (scripted client, 979 packets), both
decoded and re-encoded byte for byte by `tools/protocol/packets.py` (`python3 tools/protocol/roundtrip.py
.local/captures/cap12`: 0 re-encode differences, 4,222 of 4,222 envelopes parsed). Rules marked **source only** were read
from the decompiled game (class E) and were not seen in a capture: the numbering of ids that never occur, reliability
and channel values of unseen types, and sub-format cases no packet used. Provenance entry: `spec/PROVENANCE.md`
("spec/protocol/"). Transport below this layer: [raknet-transport](raknet-transport.md).

## Behaviour

Every game message is one RakNet message whose first byte is 0x86. A 16-bit type id follows, then a body whose layout
depends on the type and on the direction. Each type has a default reliability, ordering channel and priority; the sender
passes them to the transport per message. Types are numbered consecutively from 0 to 302 in a fixed order
([packet-ids.tsv](packet-ids.tsv)). All multi-byte numbers in bodies are **big endian** (unlike the transport's LE24
counters).

## Rules

### Envelope (E1)

| E1 | Offset | Size | Field |
|---|---|---|---|
| E1.1 | 0 | 1 | 0x86 (the first value of RakNet's user-message range). All 4,222 game packets in cap12 start with it; connection-level messages (ids below 0x86, [transport](raknet-transport.md) T4) are not game packets |
| E1.2 | 1 | 2 | type id, u16 BE, 0 to 302 in every packet seen (80 distinct (direction, id) pairs, 67 distinct ids; probe-login adds id 102) |
| E1.3 | 3 | rest | body; its length is the frame payload length minus 3 (after reassembly of split pieces). A body has no length prefix of its own; the length is how a reader knows where optional or open-ended fields stop |

The id is the position of the type in the declared list (0 first). Ids from 303 up do not exist in this build (**source
only**; none seen). A reader of an unknown id should drop the message.

Direction matters: the same id can have different body layouts to the server (c2s) and to the client (s2c). Ids seen with
two layouts: 0 (checksum), 2 (login queue), 4 (player profile), 5 (character creation), 43 (data download), 61 (animal
update), 144 (global objects), 198 (Lua commands). [login-handshake](login-handshake.md) and
[packets-first-set](packets-first-set.md) give each side.

### Primitive field types (E2)

| E2 | Type | Size | Layout |
|---|---|---|---|
| E2.1 | u8, i8 | 1 | two's complement for i8 |
| E2.2 | i16, u16 | 2 | big endian |
| E2.3 | i32 | 4 | big endian |
| E2.4 | i64 | 8 | big endian |
| E2.5 | f32, f64 | 4, 8 | IEEE 754, big endian |
| E2.6 | bool | 1 | 0 or 1; the decoder keeps the raw byte (a nonzero byte other than 1 was never seen) |
| E2.7 | string | 2 + n | length n as i16 BE (bytes, not characters), then n bytes of UTF-8; length 0 is the empty string; a null string is sent as length 0 (**source only**: malformed input is replaced, not rejected; lengths above 32,767 cannot be sent) |
| E2.8 | enum | 1 | the member's position in its declared list, u8 |
| E2.9 | list | 4 + ... | an i32 element count, then the elements (most lists); counts of other sizes are given per packet |

There is no bit packing: booleans occupy a whole byte.

### Reliability, ordering channel and priority by type (E3)

`packet-ids.tsv` lists, for every id, the default priority (0 immediate, 1 high, 2 medium, 3 low; not on the wire), the
reliability (0 unreliable, 1 unreliable sequenced, 2 reliable, 3 reliable ordered) and the ordering channel (used by
reliability 1 and 3 only), plus which side handles it (S server, C client, L client while loading). For the 67 ids seen
in cap12 (and id 102 in probe-login) the observed reliability and channel match the table except type 144 (E3.3). For the
other 235 ids the values are **source only**.

| E3 | Rule |
|---|---|
| E3.1 | Ordering channels in use: 0 general, 1 items and containers, 3 objects, 4 map and chunk data, 5 player updates, 7 animals, 8 vehicles, 9 player injuries, 10 player damage, 11 player experience, 12 player stats, 13 player effects, 14 player health. Seen in cap12: 0, 1, 4, 5, 9, 10, 11, 12, 13, 14. 3, 7 and 8 are source only |
| E3.2 | Ordering is per channel: the ordering index counts messages on that channel only (T6.5 in the transport spec). A message type that must not be delayed by bulk data has its own channel (the player stat packets 9 to 14 each have one) |
| E3.3 | The global-object packet (144) is annotated reliable (2) but the server sends it reliable ordered on channel 0 in all 238 cases, the client sends it reliable (26 of 26). A decoder must not insist on the table's value |
| E3.4 | An unreliable type larger than a datagram is sent as a reliable split message (transport T7.7) |

### Shared sub-formats (E4)

Sub-formats used by several packets. A "table" is a Lua table sent as data.

**E4.1 Lua table, world-save form** (spawn regions, object mod data). Count i32, then count entries, each: key type u8,
key, value type u8, value. Types: 0 string (E2.7), 1 f64, 2 nested table (same form, recursive), 3 bool (1 byte). Keys
seen: string (13,672) and f64 (1,046); values: f64 8,136, bool 3,616, string 1,816, table 1,150 (cap12). Entry order is
the sender's iteration order and not meaningful; a receiver must accept any order. Nesting is limited to 256 levels
(**source only**). Other type codes are an error (**source only**).

**E4.2 Lua table, network form** (global-object commands and objects, Lua commands). Same layout as E4.1 with three more
value types: 4 inventory item (a size-prefixed item save, not specified), 5 map direction (u8) and 6 dead body (an
object id save, not specified). Keys are string or f64. Seen in cap12: string keys only; values f64 (55 + 78) , string (4)
and nested table (11). Types 3 to 6 in this form are **source only** (3, bool, parses the same as in E4.1).

**E4.3 Lua table, in-game form** (character state parameters). Count i32, then entries (key type u8, key, value type u8,
value). Type codes (the key is string in all 84 seen entries): 0 i32, 1 string, 2 f64, 3 a nested E4.1 table, 4
nested E4.3 table, 5 bool, 27 null (no bytes), 28 f32, 29 i64, 30 i16, 31 u8, 32 i32 (a map direction index),
33 string (a state name), 37 i32 (a state stage), 38 string map (E4.6), 39 i32, 40 two i32. Seen: 1 and 5 only (cap12),
all others **source only**. Types 6 to 26, 34, 35 and 36 carry object references or component saves and are not
specified; a decoder must stop at them.

**E4.4 Role** (login details, connected player, extra info). name string, description string, color r g b a (4 x f32), position
i32 (sort order; 2,000 for the default "user" role), capability count u8 followed by that many u8 (the member's index
in the capability list; the default role has one: 1, "may log in"), read-only bool. Seen once as the default user role: name "user",
description "Have no capabilities.", color (0.9, 0.9, 0.9, 1.0), position 2,000, capabilities [1], read-only 1.

**E4.5 World-object reference** (object mod data). kind u8, id i16, and for kinds 1, 6 and 7 also x i32, y i32, z i8.
Kinds: 0 none, 1 floor/wall object (id = index in the tile's object list), 2 player (id = online id), 3 zombie, 4
animal, 5 vehicle, 6 dead body (id = index in the tile's corpse list), 7 other moving object (index in the tile's
moving list). Kind 1 only was seen (452 times). Kinds 0, 2 to 7 are **source only**.

**E4.6 String map.** Count i32, then count pairs of strings (key, value). Used for server options, animation events and
animation variables.

**E4.7 Position triple.** x f32, y f32, z f32 in tile units (an f32 with the integer part the tile, e.g. 10776.5 is
in tile 10776).

### What each phase of a session sends (E5)

First appearance in cap12, seconds from the first datagram. Timings of the user-driven steps depend on the user (the
capture driver pressed "Next" every 6 s); the order and request/answer pairs do not. Ids are
[packet-ids.tsv](packet-ids.tsv) ids.

| E5 | Phase | Client to server | Server to client |
|---|---|---|---|
| E5.1 | Login (0.02 s) | 1 login | 117 spawn region (4, one per region), 43 data download part (connection details, 131 parts, 133,350 bytes), 102 access denied only on refusal |
| E5.2 | Idle before the character screens (0.1 to 22 s) | 43 echo (3, 0) at 0.095; 4 load player profile at 3.2 s | 4 reply; 106 clock sync every 10 s; 191 climate update (a few per minute) |
| E5.3 | After the character screens (22.9 to 29 s) | 2 login queue request; 0 checksum; 194, 294, 218 requests; 43 requests 1 to 5; 41 chunk request lists (31 in this capture); 5 create player; 3 login queue done | 2 reply; 0 reply; 294, 218 replies; 43 data parts; 40 chunk data (828 pieces for 596 chunks); 144 global objects; 197 tile objects; 193 region data; 5 create player reply; 3 reply |
| E5.4 | Entering the world (30.4 s) | 6 player connect; then 100 time sync, 187, 209, 210, 208, 216, 297 | 7 connected player (own); 39 loaded map cells; 187; 269, 270, 275, 277 chat set-up; 188 weather; 222 extra info; 75 towing state; 192 puddles; 110 meta data; 100 reply; 125, 199, 200, 301, 129, 45, 48, 49 world state |
| E5.5 | Walking (30.6 s on) | 13 player update about twice a second; 87 character state on a state change; 51 zombie requests every 3 s; 216 chunk-state requests while chunks stream; 61 animal requests; 144 and 198 commands from Lua | 169 body-part health every 0.5 s; 168, 171, 172 every 1 s; 167, 170 every 2 s; 62 animals about every 0.2 s; 40 more chunks; 199 and 200 object changes; 106 every 10 s |

The login queue ids (2, 3) and the checksum (0) are requests the client makes whether or not the server queues it.

## Ranges and edge cases

- Largest body seen: 16,775 bytes (spawn region, 12 transport pieces). A multi-part download (type 43) delivered
  133,350 bytes in 131 parts of at most 1,024 bytes (E5.1).
- A type the receiving side does not handle is ignored (**source only**: the table's handled-by column; the server
  ignores s2c-only ids sent by a client).
- A client that sends a type its role does not allow is flagged or kicked on the server (**source only**; the capability
  per type is not in the TSV).

## Randomness

None at this layer.

## Lua-visible API

The Lua commands carried by types 144 (global objects) and 198 (client/server commands) are the transport of
`sendClientCommand(player, module, command, args)`, `sendServerCommand(module, command, args)` and the `OnServerCommand`
event; `args` is an E4.2 table (booleans, numbers and strings, tables of them). The same applies to object mod data
(type 199: `getModData()` of a world object, E4.1 table). The shipped Lua uses (cap12): module `ISLogSystem`, command
`writeLog`.

## Harness

`python3 tools/protocol/roundtrip.py <capture dir> [--json out]`; its per-type coverage table is the harness for this
file. The packet-ids.tsv table was generated by comparing the type list with the observed (reliability, channel) pairs;
the 67 ids marked `capture+source` are confirmed.

## Not specified (open)

Type ids 0 to 302 are numbered; 235 of them were not in a capture and their bodies are not specified. Capability
names per type, the exact rules that make a client send or ignore a type, the saved-object formats referenced by E4.2
and E4.3, and the packet bodies left as "tail" in [packets-first-set](packets-first-set.md) are the work of the next
spec writer.
