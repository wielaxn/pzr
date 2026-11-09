# Small packets without another owner, and the capability each packet needs

Ledger ids: net.packet.042, 044, 050, 090, 091, 093, 095, 096, 098, 099, 202 (spec/ledger/protocol.tsv), mp.misc.001 to mp.misc.006 (spec/ledger/multiplayer.tsv)
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Scope: the packet ids that no other multiplayer file covers (42, 44, 50, 90, 91, 93, 95, 96, 98, 99, 202), and one table for all 303 ids: the capability
a connection's role must hold to send the packet, and which side handles it ([packet-capabilities.tsv](packet-capabilities.tsv)). Primitive
fields: [game-packet-envelope](game-packet-envelope.md) E2 to E4. Provenance entry: `spec/PROVENANCE.md` ("spec/protocol/packets-misc.md").

Evidence: the table was produced from the game's own packet declarations by `tools/protocol/gen_packet_capabilities.py` and cross-checked two ways: its
"handled by" bits agree with the independently derived `handled_by` column of packet-ids.tsv for all 303 ids (0 differences), and every capability
name in it occurs among the 98 capability rows of the `admin` role in a stock server database (run 20261108T035200Z-cdc11d,
`tests/oracle/multiplayer/persistence/check_persistence.py`; capability names are database data). Small-packet behaviour: driver
`tools/oracle/mp_small_packets.py`, golden `.local/golden/multiplayer/small/`. Rules marked **source only** were read from the decompiled game
(class E) and not reproduced.

## Behaviour

Every game packet the server receives is first checked against its required capability. Then it is handled, or it is dropped when the server has no
handler for it. The small packets below are one-shot actions: a client reports something that happened to its player, the server applies it and, where
other players need to see it, forwards it.

## Rules

### M1 The capability gate (all ids)

| M1 | Rule | Source |
|---|---|---|
| M1.1 | Each of the 303 ids has a required capability (column `capability` of [packet-capabilities.tsv](packet-capabilities.tsv)) and a handling set (`handling`: bit 1 the server handles it, bit 2 the client handles it, bit 4 the client handles it while loading). 249 ids need only the login capability held by every role except `banned`; 6 need none (login 1, the three Google authentication ids 10 to 12, meta data 110, ping 116); the other 48 need one of 29 named capabilities, all of them rows of the admin role (list below) | the table; admin role rows |
| M1.2 | The server accepts a received packet only when its required capability is none, or the sender's role has it, or the sender is the co-op host. Otherwise, and also when the server has no handler for the id, the anti-cheat "capability" check acts with the text "<packet name>: no capability" (policy and effect: [anti-cheat](anti-cheat.md) K and net.check.capability.001) | source only for the wording; anti-cheat |
| M1.3 | The check is on the receiving side only. The capability of a server-to-client packet in the table is the one a client would need to send the same id upward; a client never checks it | source only |
| M1.4 | The `banned` role holds no capability row, so a banned connection can send only the six ids that need none | role rows (server-persistence PS2.10); source only for the effect |

Capabilities and the packet ids that need them (apart from the login capability and none):

| M1 | Capability | Ids |
|---|---|---|
| M1.5 | add item | 130 |
| M1.6 | edit item | 126, 128 |
| M1.7 | inspect player inventory | 221, 224, 225, 226 |
| M1.8 | animal cheats | 58, 67 |
| M1.9 | modify body stats | 27 |
| M1.10 | modify player stats in the player stats UI | 172 |
| M1.11 | see players stats | 227 |
| M1.12 | see message for admin | 109 |
| M1.13 | set up non-PvP zone, set up safehouses | 195, 287 |
| M1.14 | climate manager | 191 |
| M1.15 | sandbox options | 107 |
| M1.16 | connect with debug | 289, 290, 291 |
| M1.17 | create story | 299 |
| M1.18 | get statistic | 186 |
| M1.19 | PvP log tool | 229 |
| M1.20 | use debug context menu | 139 |
| M1.21 | teleport to coordinates, to player, player to another player | 223, 234, 233 |
| M1.22 | see network users, modify network users | 228 and 230, 231 |
| M1.23 | ban or unban user | 232, 259, 260 |
| M1.24 | roles read, roles write | 236, 237 |
| M1.25 | read user log, work with user log, add user log | 238, 112 and 240, 239 and 241 |
| M1.26 | answer tickets | 256, 258 |

Reading the table: 112 (world message) and 139 (sledgehammer destroy) need a capability to be **sent** by a client; the server sends them without checking. The remaining
packets of the login and play flow need only the login capability. The names in the second column are the plain-language form of the stored capability names; the stored names are in the table.

### M2 Small packet bodies

All numbers big endian. "Player" is the i16 the shared player field carries: the player slot (0 to 3) from a client, the online id from the server
(game-packet-envelope P1.1 field a).

| M2 | Id and direction | Body | Behaviour |
|---|---|---|---|
| M2.1 | 42 not required in zip, client to server, reliable, channel 4 | count i32, then count x request number i32 | the client no longer needs these chunk requests; the server cancels the queued ones. Accepted without effect for an unknown number (M3.7) |
| M2.2 | 44 chunk not ready, server to client, reliable, channel 4 | count i32, then count x request number i32 | the requested chunk cannot be served now; the client asks for it again later (source only, not provoked) |
| M2.3 | 50 zombie delete on client, server to client, reliable | count i16, then count x zombie id i16 | the zombies leave the client's world at once. The server lists only zombies removed inside the client's relevance square ([replication](replication.md) R1.2) |
| M2.4 | 90 eat food, both ways, reliable | player i16, percentage f32, the player's nutrition record, then the food item as a sized item save | the client reports a meal; the server applies it to its copy of the player (no relay in the code read). Consistent only if the percentage is at least 0 and below 100 and the item loaded |
| M2.5 | 91 drink, client to server, reliable | slot u8, amount f32 | the server removes `amount` from the player's thirst (0 = not thirsty, 1 = dying of thirst). No range check: a negative amount raises thirst (M3.1 to M3.3). A slot without a player is ignored. No relay |
| M2.6 | 93 sneeze or cough, server to client, unreliable (lowest priority) | player i16, flags u8 | bit 0 clear = sneeze, set = cough; bit 1 = muffled; bit 2 set = second sneeze animation. The client plays the voice and shows the overhead text |
| M2.7 | 95 remove blood, both ways, reliable | square x f32, y f32, z f32, only-wall bool | the server removes the blood on that square (if loaded; an unloaded square makes the packet inconsistent and it is dropped) and every connection for which the square is relevant receives the body once from the removal itself and, except the sender, a second time from the forwarding (M3.4). The clients remove the blood on receipt |
| M2.8 | 96 wake up player, both ways, reliable | player i16 | the server wakes the player (asleep flag off, asleep time 0) and sends it to the other connections; each runs the wake-up routine for it |
| M2.9 | 98 read annotated map, client to server, reliable | stash name string | the server prepares the building stash of that name (a map-reading event). No answer |
| M2.10 | 99 zombie helmet falling, server to client, reliable | is-zombie bool, character id i16, target x f32, y f32, z f32, item as a sized item save | the item drops from the head of that zombie or player toward the target point, the worn item is removed from its visuals; for a player it is also removed from the inventory and a clothing sync goes back. If the character is unknown the item falls at the target |
| M2.11 | 202 zombie descriptors, server to client, reliable | one shared descriptor save | the client registers the descriptor of a player zombie (a reanimated player) so that it looks like the dead player |

Layouts of 90, 99 and 202 contain item and descriptor saves that are formats of `spec/save/item-records.md`; they are source only here.

### M3 Oracle results (run 20261108T041514Z-843e34, normal mode server, two bots at the spawn)

| M3 | Step | Result |
|---|---|---|
| M3.1 | Thirst set to 0.600 by script; bot sends 91 with slot 0 and amount 0.25 | thirst 0.3503 one second and a half later (0.6 - 0.25 plus the natural drift of 0.0003): `amount` is subtracted |
| M3.2 | 91 with amount -0.2 | thirst 0.5505: a negative amount is accepted and raises thirst |
| M3.3 | 91 with slot 3 (no player) | no reaction, bot not kicked |
| M3.4 | 95 for the square under the bot, only-wall false | the other bot received **two** identical 13 byte packets 0.01 s apart (body `x 10640.0, y 9400.0, z 0.0, only-wall 0`), the sender received **one**. So the removal itself broadcasts to every relevant connection (the sender included) and the forwarding adds a second copy for the connections other than the sender. A client must tolerate the double delivery |
| M3.5 | 95 for a square that is not loaded (1.0, 1.0, 0.0) | nothing relayed, bot not kicked |
| M3.6 | Player asleep by script, bot sends 96 with player slot 0 | player awake afterwards; the other bot received `0000` (the sender's online id, 0, in the same 2-byte body) once; the sender received nothing |
| M3.7 | 42 with one unknown request number | accepted, no kick |
| M3.8 | A plain user sends 232 (ban or unban) with a one-byte body | the bot is kicked with the policy kick message (`UI_Policy_Kick`); the server log has a warning "Anti-cheat=Capability is triggered for connection=ann server-option=AntiCheatPermission reason=<packet name> ..." (the server option `AntiCheatPermission`, default 2, decides log or kick; anti-cheat K) |

## Ranges and edge cases

- A negative drink amount is accepted and raises thirst; a drink with a slot that has no player does nothing and does not kick.
- 95 for a square the receiving connection has not loaded is dropped silently.

## Randomness

None.

## Lua-visible API

`IsoPlayer:Say`, `IsoPlayer:setAsleep`, `IsoPlayer:isAsleep`, `getStats():remove(CharacterStat.THIRST, amount)` as the stats object of a player.

## Harness

`python3 tools/oracle/mp_small_packets.py` and `python3 tools/protocol/gen_packet_capabilities.py --check`.

## Not specified (open)

Layouts and effects of 44, 50, 90, 93, 98, 99, 202 beyond the source read (no bot can provoke them cheaply); the exact anti-cheat reaction per capability miss
(anti-cheat K).
