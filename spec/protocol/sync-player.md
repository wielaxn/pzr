# Player appearance and state sync

Ledger ids: net.packet.014 to net.packet.038 rows (see the table in "Packets"), mp.player.001 to mp.player.012
Tier: exact for the wire layouts, structural for who receives what
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence: the round-trip checker `tests/oracle/multiplayer/world/roundtrip_check.py` decodes and re-encodes every captured body of the
packets below with the codecs in `tools/protocol/mp_codecs/player.py` (0 re-encode differences over all captures in `.local/captures`).
Packets the stock **server** wrote (relays and replies) are genuine server output. Packets only a bot or the experiment driver sent
(`tools/oracle/mp_world_run.py`) are marked "accepted by the stock server": the server relayed them or showed their effect, which is the check.
Rules marked **source only** were read from the decompiled game (class E) and not seen on the wire; the provenance entry says what was read.
Envelope, primitive types and tables: [game-packet-envelope](game-packet-envelope.md) (E2, E4). Position prediction, interest
management and who simulates what: [replication](replication.md) and [simulation-ownership](simulation-ownership.md). The item save format
(inside 19 and 25): [sync-items](sync-items.md) and `spec/save/item-records.md`. Chat and speech colours: [chat](chat.md). Provenance entry:
`spec/PROVENANCE.md` ("spec/protocol/sync-player.md").

## Behaviour

A player's body, clothes and animation state reach the other clients in pieces. A remote player is created on a client when the client first
sees the player's id: either in a connected-player message (7), or because a player update (13 or 14) names an id the client does not know.
In the second case the client asks the server for the player (15) and the server answers with the connected-player message, the player's
character state (87) and the injury values (170). At join the new player's look and clothes are carried inside the connected-player message (7, other-player form, 673 bytes in the runs, [login-handshake](login-handshake.md) L11); the packets 16, 17 and 18 are **not** sent at join (the join sequence of run 20261108T044339Z-89f00f and run 20261108T043559Z-3f18ff has none) but whenever the look or clothes change afterwards. The appearance (hair, skin, beard, blood and dirt of the body) is a separate message
(16), worn clothing is another (17), the blood, dirt, holes and patches of each worn item another (18), the items in the hands another (19), items
attached to the body (belt, back, holster) another (25). Animation-driving variables a mod registered travel in 26. Three skill levels the
movement check needs travel in 209, the frequencies of carried radios in 210. Stats, experience multipliers, halo text and foraging results are
sent by the server to the owner only. The server never validates cosmetics: it applies what the owner sends and relays it.

Naming: a player has a **user name** (the account, unique, what the login used), a **character name** (forename and surname chosen at creation)
and a **display name** (what is drawn over the head and in the score list; it is the user name unless the server options say otherwise, see S9).

## Packets

Reliability and channel are the defaults of `packet-ids.tsv`; "all" in the relay column means every fully connected client except the sender
unless "incl. sender" is said; "relevant" means the clients whose loaded area or relevant position contains the subject's position (the interest
rule of [replication](replication.md)); "owner" means the connection of the player named in the packet.

| Id | Name | Direction | Reliability, channel | Server action | Relay | Evidence |
|---|---|---|---|---|---|---|
| 14 | player update unreliable | both | unreliable sequenced, 5 | same as 13 | same as 13, **keeping the type**: a 14 from a bot reached the other bots as 14 (the 13 stream of the bot's own updates continued as 13) | the stock client sends 13 only (156 packets in cap12, 0 of 14); the body is identical to 13 ([packets-first-set](packets-first-set.md) P1.1); relay: run 20261108T044339Z-89f00f |
| 15 | player data request | c2s | reliable, 0 | answers the sender with 7 for the named player, then 87, then 170 | none | S2; measured: a request for a near player returned 7, 87, 170 (and the usual health stream); for a player 200 tiles away nothing |
| 16 | human visual | both | reliable, 0 | store the visual for the player, relay | all, not the sender: the near bots, the admin bot and the bot 200 tiles away all got it (run 20261108T044339Z-89f00f) | server output seen in 3 captures (189 packets); client form relayed |
| 17 | sync clothing | both | reliable ordered, 0 | replace the worn items, relay | all, incl. sender (all five bots, the far one too, run 20261108T044339Z-89f00f) | server output 189 packets |
| 18 | sync visuals | both | reliable ordered, 0 | relay | all but the sender (received by two of the three other bots in run 20261108T044339Z-89f00f) | server output 189 packets |
| 19 | equip | both | reliable ordered, 0 | set the hand items from the ids, relay | all, not the sender | [packets-second-set](packets-second-set.md) I6; the item form S5 |
| 20 | add xp multiplier | s2c | reliable, 0 | none (server originated) | owner | S6; Lua-provoked in the experiment run |
| 21 | halo text | s2c | reliable, 0 | none (server originated) | owner | 5 server packets seen |
| 25 | attached item | both | reliable, 0 | set the attached item, relay | all, not the sender | 4 server packets seen |
| 26 | variable sync | both | reliable ordered, 0 | apply and relay | relevant, not the sender; then repeated by the server, see S7.5 | S7 |
| 27 | sync player stats | both | reliable, 0 | needs the stat-modify capability from a client; as s2c it is server originated | owner (s2c) | S8; source only |
| 28 | sync player fields | s2c | reliable, 0 | none (server originated) | owner | S8; source only |
| 29 | forage item found | c2s | reliable, 0 | raises the Lua event `OnItemFound` | none | S10 |
| 30 | forage request zone | c2s | reliable, 0 | raises `OnForageRequestZone` | none | S10 |
| 31 | forage pool | s2c | reliable, 0 | none | owner (sent by `sendForagePool`) | S10 |
| 32 | forage spot | c2s | reliable, 0 | raises `OnForageSpot` | none | S10 |
| 33 | player drop held items | c2s | reliable ordered, 1 | drops or throws the held items, then sends 19 | relevant, the sender included (the 19) (run 20261108T044339Z-89f00f) | S11 |
| 34 | clothing wetness | s2c | reliable, 0 | none | the player's own client and the clients that see the player | 10 server packets seen |
| 38 | hidden authors | both | reliable ordered, 0 | remembers who hides whom | owner | S12 |
| 209 | sync perks | both | reliable, 0 | store the three levels, relay | all, not the sender | S4; 719 relays seen |
| 210 | sync equipped radio freq | both | reliable, 0 | relay | all, not the sender | S4 |
| 187 | scoreboard update | both | reliable, 0 | S9 | requester | [packets-first-set](packets-first-set.md) P2.9, S9 |

## Rules

### Player references (S1)

| Rule | Statement | Source |
|---|---|---|
| S1.1 | A "connection player" field is an i16. From a client it is the **local slot** (0 to 3, the player index on that connection); the server looks the player up by slot on that connection and replaces it by the online id before it relays. From the server it is the **online id** | cap12 (client slot 0), relays in net-* captures (online ids 4, 8) |
| S1.2 | An "online player" field is an i16 online id in both directions (used by 20, 21 on the server side, 27, 28 and the server-to-client relays of 209, 210) | captures |
| S1.3 | An id of -1, a slot outside 0 to 3, a slot with no player on the sender's connection, or an online id with no player makes the packet inconsistent: the server drops it without a reply (no kick) | source only; "accepted" cases only |
| S1.4 | The slot in client packets 16, 17, 18, 26, 29, 30, 32, 33 and 19 is the sender's own slot; the server never lets a client act for another player (the id is resolved against the sender's connection) | S1.1 and the relays carrying the online id |

### 15 Player data request (S2)

Body: player online id i16 (2 bytes).

| Rule | Statement | Source |
|---|---|---|
| S2.1 | A client sends 15 when it receives a player update (13/14) for an id it has no player for, and when a known remote player first appears in its loaded squares | source only |
| S2.2 | The server answers only when the named player exists and either the requester has the role capability to see invisible players, or the player is not invisible and the requester's connection is relevant to the player's position (its real or predicted position). Otherwise it stays silent | source only |
| S2.3 | The answer is, in this order: the connected-player message (7, form for another player: [login-handshake](login-handshake.md) L11), the player's character-state message (87), the injury values (170). The appearance messages are not part of the answer; clients receive them when the owner (or the server) sends them | source only |

### 16 Human visual (S3)

Body: player i16, then the visual save, in this order. All colours are three bytes r g b (0 to 255). "Present" bits are in `flags`.

| Field | Type | Meaning |
|---|---|---|
| flags | u8 | bit 2 beard colour present, 4 hair colour present, 8 skin colour present, 16 beard model present, 32 hair model present, 64 skin texture name present |
| hair colour, beard colour, skin colour | 3 x u8 each | in this order, each only when its bit is set |
| body hair | i8 | -1 in all captures (no body hair); a body-hair level index |
| skin texture | i8 | index of the skin texture, 0 to 3 seen (3 seen) |
| zombie rot stage | i8 | -1 for players |
| skin texture name | string | only when bit 64 |
| beard model | string | only when bit 16 ("Full" seen) |
| hair model | string | only when bit 32 ("GrungeyBehindEars" seen) |
| blood | u8 count n, then n x i8 | blood amount per body part, 18 parts (the body-part list of [packets-first-set](packets-first-set.md) P2.1 plus Back); 0 seen |
| dirt | u8 count, then count x i8 | same shape |
| holes | u8 count, then count x i8 | same shape |
| body visuals | u8 count, then that many item visuals (S3.3) | visuals of body-level decals; 0 seen |
| non attached hair | string | empty seen |
| flags 2 | u8 | bit 2 natural beard colour present, 4 natural hair colour present |
| natural hair colour, natural beard colour | 3 x u8 each | only when set, in this order (hair first) |

Observed: 104 bytes for a bearded, haired character (flags 60 = 4+8+16+32, hair colour (149, 64, 64), skin (255, 255, 255), skin texture 3, beard "Full",
hair "GrungeyBehindEars", flags 2 = 6, natural colours (149, 64, 64)), 189 packets in 3 captures, all re-encoding byte for byte.

| Rule | Statement | Source |
|---|---|---|
| S3.1 | A client sends 16 for its local player after it changes its look (character customisation in game, a haircut, a shave) and once when the character is created. The server stores the visual, then sends the same body (player replaced by the online id) to every other fully connected client. A client that receives it replaces the remote player's visual and rebuilds the model next frame | source only for the triggers; the relay: accepted by the stock server in the experiment run |
| S3.2 | The server also sends 16 for the player to clients in range when the server itself changes the look (Lua `sendVisual` / `syncVisuals`); it uses the relevance rule (not the "all" rule) there | source only |
| S3.3 | Item visual (inside body visuals, also used in 19): flags u8 (1 tint, 2 base texture, 4 texture choice, 8 hue, 16 decal); full type string; alternate model string; clothing item name string; tint 3 x u8 if bit 1; base texture i8 if bit 2; texture choice i8 if bit 4; hue f32 if bit 8; decal string if bit 16; then six lists, each u8 count then count x i8: blood, dirt, holes, basic patches, denim patches, leather patches | source only for the field order (no captured packet had a body visual) |
| S3.4 | A server must accept any visual from the owner; the receiving clients tolerate counts different from 18 (surplus bytes are read and dropped, missing parts keep their value) | source only |

### 17 Sync clothing (S4a)

Body: player i16, worn item count u8, then per worn item (the order is the worn-item order of the owner):

| Field | Type | Meaning |
|---|---|---|
| item id | i32 | the item's id in the owner's inventory |
| item type | string | full type, for example `Base.Belt2` |
| location | string | the body location name with its namespace, for example `base:belt`, `base:tshirt`, `base:socks`, `base:shoes` (observed) |
| texture choice | i32 | -1 when none |
| base texture | i32 | 0 or -1 |
| tint | 4 x f32 | r g b a, (1, 1, 1, 1) for no tint; (0.698, 0.698, 0.698, 1) seen on a polo shirt |
| patch count | u8 | patches sewn onto this item |
| per patch | body part u8, tailor level u8, fabric u8, has hole bool | fabric: 0 cotton, 1 denim, 2 leather (the order of the fabric list; **source only**) |

Observed: 306 bytes for a 6-item outfit; 189 packets.

| Rule | Statement | Source |
|---|---|---|
| S4a.1 | Sent by the owner when it dresses or undresses, and by the server (to every connected client, including the owner) when clothes change on the server (damage, patching, a zombie helmet falling). The relay of a client packet goes to **every fully connected client including the sender** | source only; the relay set is code reading |
| S4a.2 | The receiver compares the list with the player's worn items: worn items missing in the list are removed; listed items not worn are fetched from the player's inventory by id, or **created from the type string when the inventory has no such id** (and given that id), then worn at the named location; for a remote player the tint, base texture and texture choice are copied onto the item's visual | source only |
| S4a.3 | The receiver then fires the Lua event `OnClothingUpdated(player)` and rebuilds the model | source only |
| S4a.4 | The server treats the list as authoritative for what the player wears; it does not check that the item exists in the player's inventory or that the location fits the item | source only |

### 18 Sync visuals (S4b)

Body: player i16, visual count u8 (the number of worn item visuals, in the order of the owner's current item visuals), then per visual:
18 body-part records, each: basic patch bool, denim patch bool, leather patch bool, hole bool, dirt f32, blood f32 (12 bytes); then the patch list
(u8 count, each body part u8, tailor level u8, fabric u8, has hole bool); then a clothing flag bool, and when set dirtiness f32, blood level f32,
condition i32. After all visuals: a weapon flag bool, and when set the weapon item id i32 and its blood level f32.

Observed: 1,154 bytes for a 5-item outfit (2 + 1 + 5 x 230 + 1: each visual is 18 x 12 = 216 bytes of parts, 1 patch count, 1 clothing flag, 12 clothing bytes), 189 packets. Decoded values in the samples: all patch and hole flags 0, dirt and blood 0.0, clothing flag 1, dirtiness 0.0, blood level 0.0, condition 10.

| Rule | Statement | Source |
|---|---|---|
| S4b.1 | The server relays 18 to every other fully connected client. The receiver asks its own copy of the player for the current item visuals and **only applies the packet when the visual count equals its own count**; otherwise it logs an error and ignores the packet (so 17 must always be delivered before 18 on one ordered channel, which is why both use reliable ordered channel 0) | source only |
| S4b.2 | Per visual the receiver clears the item's patches, then re-applies basic, denim and leather patches and holes per body part, and sets dirt and blood per part, then the patch list, then the clothing values | source only |

### 19 Equip (S5)

Client to server: player slot i16, primary item id i32, secondary item id i32 (-1 = empty; equal ids = one two-handed item) (accepted by the stock server, 12 packets).
Server to client: player online id i16, then for each hand a status u8 (0 empty, 1 item present, 2 secondary only: same item as the primary) and for
status 1 the item save **with a size prefix** (i32 byte count, then the item save of [sync-items](sync-items.md)), a visual flag bool and, when set,
an item visual (S3.3). The decoder `player.py` splits at the size prefix, so the item save stays opaque. Observed 950 server packets: hands empty (4 bytes) and
hands full (53 bytes with a bat, 96 bytes with an axe held in both hands: primary status 1, secondary status 2).

| Rule | Statement | Source |
|---|---|---|
| S5.1 | The server sets the hand items from the ids against the sender's own inventory (an unknown id leaves the hand empty), then relays the **server form** to all other fully connected clients | accepted by the stock server (run 20261105T004403Z-dbba15) and relay seen |
| S5.2 | A receiving client builds the remote player's hand item from the saved item, attaches it to the remote player's inventory and shows it; for its own local player the packet is ignored | source only |
| S5.3 | After a drop or throw request (S11) the server sends the player's hand state with 19 to the clients relevant to the square **including the sender**; the far bot got none (run 20261108T044339Z-89f00f: hands empty, body 4 bytes) | oracle run |

### 20 Add XP multiplier (S6)

Body: player online id i16, perk index i8 (position in the perk list, `spec/data/perks.tsv`), multiplier f32, minimum level i32, maximum level i32.
Sent to the owner only (measured, run 20261108T044339Z-89f00f: one 20 to the owner, nobody else) when the Lua call `addXpMultiplier(player, perk, multiplier, minLevel, maxLevel)` runs on the server; the client then adds a
multiplier for that perk between the two levels. A dead player is ignored. The server also applies it to its own copy first.

### 21 Halo text (S6b)

Body: player online id i16, text string, separator string. The text is the marked-up line shown over the head, for example
`[col=0,255,0]+1 Long Blunt[/] [img=media/ui/ArrowUp.png,0,255,0]` with separator `[br/]` (seen in server output, 5 packets, when a skill level rose).
Sent to the owner only, once for each line the server's halo helper queues for a player. The client adds the line to its halo queue for that player.

### 26 Variable sync (S7)

Body: player i16, variable name string, kind u8 (0 string, 1 boolean, 2 float), value (string, bool, f32).

| Rule | Statement | Source |
|---|---|---|
| S7.1 | A client sends 26 for its local player when it sets an animation variable whose name is in the **sync list**; the sync list starts empty on the stock client and server and is filled by the Lua call `addVariableToSyncList(name)` (no shipped Lua calls it) and, on the server, by every name the server receives in a 26 | source only |
| S7.2 | The server applies the value to its copy of the player, adds the name to its sync list, and relays to every other client whose relevance rule contains the player's position | source only; accepted by the stock server in the experiment run |
| S7.3 | When a client joins, the server sends it, for every other living player, one 26 (kind string) per name in the server's sync list for which the player has a value | source only |
| S7.4 | A name that is empty makes the packet inconsistent and it is dropped | source only |
| S7.5 | **Observed repeat** (run 20261108T044339Z-89f00f): after the server accepted a 26 with name `pzrtest` from the bot (kind boolean, then kind float), the near bots received, besides the relayed packet (kinds 1 and 2 as sent), a stream of further 26 packets for that player with kind 0 (string) and value `true`, 7 to 8 in each 2.5 s window (about 3 per second), and a bot that joined later received them too. So a name that has entered the sync list is resent to every relevant client at the rate of the player update stream, in string form. A clean-room server must be able to produce and a client to tolerate this stream | oracle run; mechanism not determined |

### 27 Sync player stats and 28 Sync player fields (S8)

27 body: player online id i16, bit set i32, then one f32 per set bit in ascending bit order. Bits are positions in the fixed alphabetical stat list: 0 anger, 1 boredom, 2 discomfort,
3 endurance, 4 fatigue, 5 fitness, 6 food sickness, 7 hunger, 8 idleness, 9 intoxication, 10 morale, 11 nicotine withdrawal, 12 pain, 13 panic, 14 poison, 15 sanity,
16 sickness, 17 stress, 18 temperature, 19 thirst, 20 unhappiness, 21 wetness, 22 zombie fever, 23 zombie infection (the 24 names of the Lua `CharacterStat` list). A bit set of -1 means that the
nutrition save follows instead (weight, calories, lipids, proteins, carbohydrates: a save format, kept opaque).

| Rule | Statement | Source |
|---|---|---|
| S8.1 | The server sends 27 to the owner when Lua calls `syncPlayerStats(player, bits)` (the shipped farming script calls it with bit 2) and when the endurance or other stats must be corrected after fitness exercise; the client writes the values into its stats. Measured (run 20261108T044339Z-89f00f): `syncPlayerStats(player, 3)` and `syncPlayerStats(player, 16777215)` each sent one 27 to the owner only | oracle run |
| S8.2 | A client may send 27 only with the capability to modify body stats (admin tools: `sendPlayerStat`, `sendPlayerNutrition`, the player stats window); the server sets the values and sends them back to the owner | source only |
| S8.3 | 28 (server to owner) body: player online id i16, bit set u8, then in bit order the blocks of the set bits: 1 known recipes (i32 count, strings), 2 traits (a save), 4 books already read (i32 count, strings), 8 body damage main fields (a save), 16 reading flag (bool), 32 fitness (a save), 64 craft history (i32 count, each: name string, count i32, last craft time f64) | source only; the codec decodes the string and number blocks |
| S8.4 | 28 is sent to the owner when the server changes recipes, traits or books of that player; there is no client-to-server form (the table lists it as server handled only because the capability table does) | source only |

### 29 to 32 Foraging (S10)

| Id | Direction | Body | Effect |
|---|---|---|---|
| 29 | c2s | player slot i16, item type string, amount f32 | server raises the Lua event `OnItemFound(player, type, amount)`; the Lua call `sendIconFound(player, type, distance)` on a client sends it |
| 30 | c2s | player slot i16, focus string | server raises `OnForageRequestZone(player, focus)` (call `sendForageRequestZone`) |
| 31 | s2c | player online id i16, zone id string, icon table (world-save form E4.1) | client raises `OnForagePool(player, zoneId, icons)`; sent by the server Lua call `sendForagePool(player, zoneId, icons)` |
| 32 | c2s | player slot i16, icon id string | server raises `OnForageSpot(player, iconId)` (call `sendForageSpot`) |

The packets only carry the Lua events; what the events do is in the shipped foraging Lua (`forageServer`, `forageClient`) and is covered by the Lua spec, not here.
Measured (run 20261108T044339Z-89f00f): after 29, 30 and 32 from one bot (no kick) the shipped forage server Lua answered the request with one 31 to that bot only.

### 33 Drop held items (S11)

Body: player slot i16, x i32, y i32, z i8 (the square), flags u8 (1 drop primary, 2 drop secondary, 4 throw), and when flag 4: target x i32, y i32, z i8.

| Rule | Statement | Source |
|---|---|---|
| S11.1 | With flag 4 the server throws the held item toward the target square; otherwise it drops the held items named by flags 1 and 2 on the square (x, y, z) | source only |
| S11.2 | Afterwards the server sends 19 (the player's hands) to the clients relevant to the player, sender included | oracle run |
| S11.3 | The packet's reliability is reliable ordered on channel 1, the channel of item and container changes, so it stays ordered with the item transactions | packet-ids.tsv |

### 34 Clothing wetness (S12b)

Body: player online id i16, count u8, then per item: item id i32, wetness f32 (0 to 1). Observed: 35 bytes for 4 items (wetness 0.23, 0.14, 0.29, 0.29),
sent in server output in a run with rain, 10 packets. The client sets the wetness of the named worn clothing of that player.

### 38 Hidden authors (S12)

Body: hidden bool, name count u8 (at most 127), then that many user-name strings. Client to server: the sender wants to hide (true) or show (false)
the map symbols of the named authors; every name must be a connected player's user name or the whole packet is dropped. The server stores the set per
user (file `hidden_authors.ini` in the save) and at login sends the user its set (hidden true), in chunks of 127 names. The client records the names
locally; the map UI uses them to skip the author's shared symbols (the map UI is not in this spec).

### 209 Sync perks, 210 Sync equipped radio frequencies (S4)

209 client to server: player slot **u8**, sneak level i32, strength level i32, fitness level i32 (13 bytes; sent once at entry, [packets-first-set](packets-first-set.md) P1.3).
Server to client: player online id i16 (not a byte), then the same three i32 (14 bytes). The server stores the levels on the player (they feed its movement check)
and sends the relay to every other connection, **near or far** (719 relays seen; run 20261108T044339Z-89f00f: the bot 200 tiles away received both 209 and 210).
210 client to server: slot u8, count i32, then count x i32 frequency (the frequencies of the radios in the inventory); server to client: online id i16, count, frequencies.
The client replaces its list for that remote player.

### Names, tags, overhead text and the players list (S9)

| Rule | Statement | Source |
|---|---|---|
| S9.1 | The players list (187): the client sends an empty request; the server answers with count i32 and per player: user name string, display name string, ping i16 (plus a 64-bit Steam id before the ping when the server runs in Steam mode). It lists every fully connected connection's players (up to 4 per connection) | cap12; bot runs |
| S9.2 | A requester without the capability to see connected players gets the display name in the user-name slot, so the list never shows account names to ordinary players. The option `DisableScoreboard` makes the answer contain only the requester's own entry; `HideAdminsInPlayerList` leaves out connections whose role may hide from the user list | source only |
| S9.3 | The ping is the connection's last measured round trip (ms) | source only |
| S9.4 | The display name over a head is the user name when `DisplayUserName` is true (default true), otherwise the character name (forename and surname when `ShowFirstAndLastName` is true, forename only otherwise); `UsernameDisguises` and `HideDisguisedUserName` blank the name of a player whose disguise (mask) hides the face; `MouseOverToSeeDisplayName` (default true) shows the name only while the mouse is over the player. A change of these options reaches clients with 114 (sync-world W2.5) and each client then recomputes all display names | option names from the server ini; behaviour source only |
| S9.5 | The overhead speech text and its colour are chat features ([chat](chat.md)); the colour travels in packet 213 (speech colour) | cross-reference |
| S9.6 | A role can give a player a tag (a short coloured prefix); it is part of the role data sent in connected-player messages and in 222 (extra info), see the access spec | cross-reference |
| S9.7 | Voice chat (options `VoiceEnable` default true, `VoiceMinDistance` 10, `VoiceMaxDistance` 100, `Voice3D` true; console `voiceban <user>` / unban) runs on a separate voice transport (its own UDP stream, not the game packets). The only game packets involved are 297 (the list of radios a client can hear, sent so the server can route radio voice by frequency and distance; relayed to the other clients with the sender's online id) and 210 (equipped radio frequencies). What is observable with bots: a 297 is accepted with no kick; its relay was not seen on the scratch server (voice natives absent). Voice frames, mute state and the push-to-talk behaviour are **not specified** (need a client with a microphone and the voice library) | source only for the routing; not observable with bots |

## Ranges and edge cases

- Slot 0 is the only slot the bots use; split-screen players have slots 1 to 3 and send the same packets with their slot.
- A packet naming a player that left is dropped. A packet whose item count does not match (18) is ignored by the receiver, not by the server.
- 17 carries up to 255 worn items (count is a u8); the stock outfits are 5 to 8 items.
- Strings are the usual i16 length strings; the item type and location strings are not validated by the server.
- The server relays visual changes while the sender is dead or invisible; interest filtering applies only where the table says "relevant".

## Randomness

None at the wire level. A newly created character's look is random (the client picks it in the character screen), not specified here.

## Lua-visible API

`sendVisual(player)`, `sendClothing(player)`, `syncVisuals(player)` (resend appearance), `sendPlayerExtraInfo(player)`, `addXpMultiplier(player, perk, multiplier, minLevel, maxLevel)`,
`syncPlayerStats(player, bits)`, `sendPlayerStat(player, stat)`, `sendPlayerNutrition(player)`, `sendPlayerStatsChange(player)`, `addVariableToSyncList(name)`,
`sendIconFound`, `sendForageRequestZone`, `sendForagePool`, `sendForageSpot`, `getOnlinePlayers()`, `getPlayerByOnlineID(id)`, `getPlayerFromUsername(name)`,
`player:getUsername()`, `player:getDisplayName()`, `player:getOnlineID()`, `player:setAttachedItem(location, item)`; events `OnClothingUpdated`, `OnEquipPrimary`,
`OnEquipSecondary`, `OnItemFound`, `OnForageRequestZone`, `OnForageSpot`, `OnForagePool`, `OnScoreboardUpdate`.

## Harness

`python3 tests/oracle/multiplayer/world/roundtrip_check.py` (all captures) and `python3 tools/oracle/mp_world_run.py --only player` against a scratch stock server
(`.local/golden/multiplayer/world/<run id>.jsonl`, kind `rx` rows labelled "ann sends 16", "ann sends 17", ...).

## Not specified (open)

The item visual and body visual lists with entries (never captured); the traits, body damage and fitness saves inside 28; the nutrition save inside 27; voice chat; the exact
triggers on the stock client of 16/17/18 (needs the UI); whether any stock client path sends 14.
