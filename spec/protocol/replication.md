# Replication: who is told what, when, and how the receiver follows it

Ledger ids: mp.repl.001 to mp.repl.030 (spec/ledger/multiplayer.tsv, area replication)
Tier: exact for the interest rules and the periodic rates, structural for the receiver's behaviour
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Scope: the stock game's replication behaviour as parity, so that a clean-room server and client can interoperate with a vanilla
peer and so that the owner knows what the original does badly. Not a design: nothing here proposes how our own later replication
layer should work. Layouts of single packets are in [packets-first-set](packets-first-set.md), [packets-second-set](packets-second-set.md)
and the per-area files; authority per kind is in [simulation-ownership](simulation-ownership.md); the checks the server runs on what
clients claim are in [anti-cheat](anti-cheat.md); the envelope, reliability and channels in
[game-packet-envelope](game-packet-envelope.md) E3. Provenance entry: `spec/PROVENANCE.md` ("spec/protocol/replication.md"). The other multiplayer files and the per-id coverage table are listed in [multiplayer-coverage](multiplayer-coverage.md).

Evidence: stock-client capture `cap12` (4,222 game packets, steady state taken from second 60); scripted-client runs with the
logging proxy on the stock dedicated server, golden files `.local/golden/multiplayer/replication/<run id>.jsonl`, captures
`.local/captures/net-<run id>`; driver `tools/oracle/mp_replication.py`, checker `tests/oracle/multiplayer/replication/check_replication.py`.
Runs (`.local/golden/multiplayer/replication/`): rates 20261108T034951Z-61b215, relevance 20261108T035349Z-c2e1d4, zombies 20261108T035659Z-197e8e, join 20261108T035811Z-5c0673, leave
20261108T035853Z-eafbdc, zombie relay 20261108T042535Z-4bc8d7 (`tools/oracle/mp_zombie_relay.py`). Rules marked **source only** were read from the decompiled game (class E) and not reproduced, with the reason.

## Behaviour

The server is the hub. Each client owns its own character's position and the simulation of the zombies and animals the server assigns to
it (who owns what: simulation-ownership). A client sends its owned state to the server; the server stores it and forwards it to the
other clients that are "relevant" to that place. Server-owned state (time, weather, stats of the receiving player, object and
container changes made by the server) is sent to the clients concerned, mostly on change and some on a fixed interval. A receiver
follows a remote character by walking its own copy toward the reported target; it does not interpolate between two reported
positions. Nothing is rewound: there is no lag compensation on the server.

## Rules

### R1 Interest: the relevance square

| R1 | Rule | Source |
|---|---|---|
| R1.1 | Every connection has, per local player (slot 0 to 3), a **last reported position** and a **relevant range**. The range in chunks is `clamp(view range, 12, 20) / 2 + 2` with integer division, where the view range is the byte the client sends in its player-connect packet (6, second field; the stock client sends 13, the bots 13). 13 gives 8 chunks, 12 gives 8, 14 gives 9, 20 gives 12 | cap12 (13), run c2e1d4 (12, 13, 20) |
| R1.2 | A place (x, y) is **relevant** to a connection when, for some slot, `abs(px - x) <= range x 8` and `abs(py - y) <= range x 8` where (px, py) is that slot's last reported position: a square (Chebyshev distance) of 64 tiles for the stock view range, not a circle. The test is inclusive and uses the tile coordinate as a float | run c2e1d4: a mover 62 tiles away east was relayed to the receiver in full, at 63.5 (walking 62 to 65) in part, at 64.5, 66, 70 (north), 80 and 65/65 diagonal not at all, 60/60 diagonal in full; receiver with view range 20: 95 in part, 97 and 110 not at all; with view range 12: 62 in full, 66 not at all |
| R1.3 | The last reported position is the position in the receiver's own latest player update (packets 13 and 14), not the position of its character on the server. Until the first update after the player-connect packet it is the position the server loaded the character at. Vehicle seat transfers also set it | run c2e1d4; source only (the seat case) |
| R1.4 | A second, bigger region, the **connect area** (the loaded chunk map square of a client), counts as relevant too but is set only for split-screen "co-op" joins (packets 8 and 9); it is empty for an ordinary client | source only (co-op joins are not available in a dedicated server run) |
| R1.5 | Zombie ownership uses the range reduced by 2 chunks: a zombie is assignable to a connection when it is inside the square `(range - 2) x 8` = 48 tiles around the player (the stock view range). The server relays the reports of an owned zombie (48, 49) to the other connections for which the zombie's reported place is inside `(range - 2) x 10` = 60 tiles (Chebyshev, inclusive) | ownership edge between 46.6 and 48.3 tiles: simulation-ownership Z3; the run `zombies` agrees (of eight zombies placed at 6, 15, 30, 45, 55, 62, 70 and 85 tiles the standing bot's owner list named 4, the first four); the relay edge is measured in run 20261108T042535Z-4bc8d7 (`tools/oracle/mp_zombie_relay.py`): a bot that owned a zombie reported it at x + 0.5 every 0.5 s with packet 46 and a second bot, jumped to growing distances east of the zombie, received records for it at 39.5, 57.5, 59.0 and 60.0 tiles from the reported place (16 or 17 of 18 reports as 48, 1 to 3 as the reliable 49) and none at 61.5 and 69.5 |
| R1.6 | A player does not take part in the relay of a player who is **invisible** (admin invisibility): the update is withheld from every connection whose role lacks the capability to see invisible players | source only |
| R1.7 | A player-update relay in the reliable form (13) is sent regardless of position to every connection whose role sorts after the sender's (a larger sort position, 2,000 for the default user role, 7,000 for admin) and to every connection with the default admin role. So admins see all players everywhere, ordinary players only inside R1.2 | source only (not run: needs two roles in range) |
| R1.8 | The world around a player is kept loaded on the server by 64 by 64 tile cells. A cell is **loaded** when it overlaps the square of half width `view range / 2 x 8` = 48 tiles (view range 13) around a player's position, and is **unloaded** when none of its four corners is relevant (R1.2: 64 tiles) to any connection. The loaded cells of a client are announced by the "loaded map cells" packet (39: slot, centre tile x and y, chunk grid width 13, then one bool per cell of a rectangle of 3 by 3 cells for view 13) at connect, after the player's cell changes and again as each cell finishes loading. Measured (run 20261108T042834Z-c4aa63, `tools/oracle/mp_cells.py`, one bot): at connect three packets, flags `000000000`, `010010000`, `111111000` within 1.9 s (6 of 9 cells are loaded: the 3 by 2 cells overlapping the 96 by 96 tile square; the third row is outside it). After the bot's reported position jumped 200 tiles east: the first packet with the new centre came 0.1 s later (`000000000`), then `010000000` (0.64 s), `110010000` (0.8 s), `111110000` (1.04 s), `111111000` (1.33 s); the square at the old place, readable by script before, was gone (no grid square) at the first probe 3 s after the jump and stayed gone for the next 160 s, the new place stayed loaded | run c4aa63 |

### R2 When the sender sends: periodic and event-driven traffic

Rates of the traffic the stock server sends to one idle or walking client and of what the stock client sends. "Median gap" is the median
time between consecutive packets of that type at the receiver. Bytes are body bytes.

**Server to client, per connected player (all measured in run 61b215, 30 s idle plus 36 s walking, and cap12):**

| R2 | Packet | Content | Interval | Body bytes | Source |
|---|---|---|---|---|---|
| R2.1 | 169 player health (per body part) | own body parts | 0.50 s (0.489 to 0.513) | 70 | exact, 88 of 88 in cap12, 60 of 60 idle |
| R2.2 | 168 player stats, 171 player effects, 172 player experience | own stats, effects, xp | 1.00 s | 160, 38, 84 | exact |
| R2.3 | 167 player damage, 170 player injuries | own damage state, injuries | 2.00 s | **2,350**, 22 | exact; 167 is the largest regular packet |
| R2.4 | 106 sync clock | server game clock | 10.0 s | 9 | exact |
| R2.5 | 192 sync puddles | puddle state | 10.0 s | 12 | exact |
| R2.6 | 197 sync iso object | a 30-byte sync of a hutch object in the spawn area that arrives every 3.5 s in every run (sync-world-objects; layout packets-first-set P4.6) | 3.5 s | 30 | exact (3.49 to 3.51) |
| R2.7 | 45 zombie list | zombies this client owns | on change; at least every 3.0 s while the list is not empty | 2 + 2 x n | exact (3.097 median, 3.0 min, 13 in 40 s); the older value 2.2 s in simulation-ownership Z5 came from a run in which the list kept changing |
| R2.8 | 48 zombie synchronisation unreliable, 49 reliable | relays of zombies owned by others; an empty keep-alive when there is nothing to say | the sender is visited at least every 3.8 s per connection (immediately when it has records); the packet goes out as the reliable form 49 when a 5.0 s limiter has expired at that moment, else as 48 | 3 bytes when empty | idle standing runs: 48 median gap 3.7 s (3.6 to 7.4); the zombies run (40 s, 4 owned zombies) had 3 packets of 48 and 8 of 49, gaps 3.6 to 7.3 s, so most keep-alives were the reliable form; the limiter rule is source only |
| R2.9 | 62 animal update unreliable, 61 reliable | animals inside 60 tiles | per animal 0.8 s when on the receiver's screen, 1.0 s otherwise; at most 150 animals per packet; reliable form every 2.0 s | 579 mean | cap12: 62 median gap 0.201 s (0.091 to 0.997, 3.4 per second, one client with a pen); the per-animal times are source only |
| R2.10 | 70 vehicle update | each vehicle relevant to the client | the server visits vehicles every 100 ms; driver-owned physics are sent by the owner at most every 300 ms (150 ms at speed) and the reliable form every 500 ms | 24 (body, short form) | 16 packets per 8 s with vehicles in range (run c2e1d4); the 100, 300, 150, 500 ms values **source only** |
| R2.11 | 118 world map player position | positions for the map | 1.0 s | | source only (see sync-world) |
| R2.12 | 116 ping | transport ping of the game layer | 1.0 s | | source only |
| R2.13 | 186 statistics | server statistics to admins | 1.0 s | | source only |

**Client to server (stock client, cap12 from second 60, 43 s):**

| R2 | Packet | Interval | Notes |
|---|---|---|---|
| R2.20 | 13 player update | one every 0.6 s while standing and while moving (medians 0.604 and 0.594; values are multiples of about 0.1 s between 0.09 and 0.81), with an extra update 0.1 to 0.4 s after a change of standing/moving and on a change of direction, square or animation flags; 2.26 packets per second overall including those | the bot driver sends 0.4 s standing and 0.2 s walking; both are accepted. Type 14 (the unreliable form) was never sent by the stock client in cap12 or in the bot runs; the server accepts it and forwards it with its own type (R3.2) |
| R2.21 | 46 zombie simulation | 3.09 s median (1.98 to 4.02), body 799 | whole-list report of owned zombies |
| R2.22 | 51 zombie request | 3.10 s | ids the client sees and does not know |
| R2.23 | 61 animal request | 1.02 s | |
| R2.24 | 87 character state | on state change, median gap 0.37 s while walking | |
| R2.25 | 216 chunk object state request | 0.10 s while chunks stream in (27 in 43 s) | one per chunk received |
| R2.26 | 41 chunk request list | on entering a new chunk, with at most one list per 0.12 s (bots) | |
| R2.27 | 297 sync radio data | 3.0 s | |

R2.30 Source-only values for client senders not exercised: the owner of a zombie sends the reliable simulation form once per second and the
unreliable form otherwise; the time between zombie-owner reports is bounded by a minimum of 200 ms and a maximum of 3.8 s in the
declarations of the original, but the declarations are not used by the code that was read (see R7.2).

### R3 Relays: what the server forwards and with which reliability

| R3 | Rule | Source |
|---|---|---|
| R3.1 | A player update (13 or 14) from a client is forwarded to every other fully connected connection for which the sender's reported position is relevant (R1.2) and who may see the sender (R1.6), plus the R1.7 connections. The bodies are identical except that the player id is the sender's online id | run c2e1d4: a receiver standing at the spawn got every update of the mover that was inside 64 tiles (44 of 44 at 40 and 62 tiles) |
| R3.2 | The relay keeps the type the sender used: 13 comes out as 13 (reliable ordered, channel 5), 14 as 14 (unreliable sequenced, channel 5) | cap/bot runs for 13; 14 source only |
| R3.3 | A client that is not relevant gets no player update for a player that is out of range. When the player comes back into range, the next update arrives; the client then looks the player up and, if it does not know the id, asks for its data with the player data request (15) and the server answers with the connected player (7), equip (19), extra info (222) and the visual packets | source only (the ask); run c2e1d4 shows the stop |
| R3.4 | Other types the server forwards on arrival, each only to relevant connections unless noted: 87 (state), 94 (blood), 62/48/49 (R2), 129 and 125/126 (item changes), hits (152, 159 and the typed hits) by their own rules, see pvp, 198 (Lua command, to the addressed client or relevant ones: the sender chooses) | the per-kind files |
| R3.5 | The packet buffer of a connection is one megabyte; a packet cannot be larger. An unreliable message bigger than a datagram is sent reliable and split (game-packet-envelope E3.4). The ping packet buffer is 50 bytes | source only |

### R4 What a client is sent when it joins, and when another player joins

Run 5c0673: three bots; the first two had been in the world 5 s when the third joined. Counts are of the third bot's packets from its login to
1.1 s after its first world packet (`s2c_during_login`) and the next 10 s.

| R4 | Rule |
|---|---|
| R4.1 | During login the new client receives: 2, 3, 4, 5 (queue, profile, create player), 117 four spawn regions (66,976 bytes in total with the connection details), 43 (157 parts, 159,425 bytes), 40 chunk pieces (250 pieces, 193,146 bytes for the chunks around it), 215 chunk object state replies (49 pieces of 77 bytes: one per chunk), 193 iso region data (12,040 bytes), 294 radio server data (436), 218 fishing data (16), 269 chat set-up, 270 join chat x5, 275 add chat tab x5, 277 |
| R4.2 | When the client sends its player-connect (6) the server answers with 7 connected player for **every** player, including the new one (3 packets of 584 bytes mean in this run), then for each other existing player: equip (19), character state (87), injuries (170); a client also receives 222 extra info per player. Order seen: 269 270 275 170 270 275 270 275 270 275 270 275 277 222 222 7 222 7 19 87 7 19 170 187 |
| R4.3 | The new client gets 100 time sync, 106 clock, 188 weather, 191 climate (149 bytes), 192 puddles, 110 meta data, 75 towing state, 187 scoreboard, 39 loaded cells, 45 zombie list, 48 zombie synchronisation (3 bytes, empty keep-alive), 70 vehicle updates for vehicles near it (8 packets in the first second) and the periodic own-state packets of R2 straight away (167 to 172 in the first second) |
| R4.4 | The existing players are told of the new one by 7, 222 and a first 13; the first 13 relay reached an existing bot 0.1 s after the join |
| R4.5 | A joining player must be inside the relevant range of another player for that other player to receive the 7 and the later updates: 7 is sent to **every** connection regardless of position (the new player is announced to all, not only to relevant ones) | run 5c0673 (bots at the same spawn); the "regardless of position" part is source only |
| R4.6 | A late joiner gets no replay of earlier item, object, container or fire changes (129, 132, 125, 126, 130, 139, 203): the state of the world around it comes with the chunk data, the iso region data (193), the chunk object state replies (215), the global objects (144) and the periodic object syncs (197). Changes made while the client was out of range are lost to it until it receives the chunk again | sync-world-objects (run 20261108T041514Z-5f620f) |

### R5 Leaving and returning

| R5 | Rule |
|---|---|
| R5.1 | When a client closes the connection (transport disconnect) every other client receives one 105 player timeout (2 bytes, the leaver's online id) at once, and no further updates for it | run eafbdc |
| R5.2 | The character is saved at that moment. Logging in again as the same account shows the character at the same position (10646.5, 9400.5 before and after), with the same inventory and a world clock that continued from the saved time | runs eafbdc and the persistence restart (server-persistence PS3) |
| R5.3 | On return the rest of the world receives 7 (673 bytes), 19, 222 twice and the periodic traffic again; the returning client's first update reaches the others within 0.2 s | run eafbdc |
| R5.4 | A player update with the "disconnected" flag set (field `l` of P1.1) is sent by a client that is closing; the receivers then clear the zombie targets that player had. A packet 105 follows from the server | source only |
| R5.5 | A client that sends no player update for 30 s counts as a violation of the player check; see anti-cheat S4 | source only |

### R6 Bandwidth and sizes

| R6 | Value | Source |
|---|---|---|
| R6.1 | Idle steady state, one client, s2c: 2,350 / 2 + 160 + 2 x 70 + 22 / 2 + 38 + 84 + 9 / 10 + ... = about 1.6 KB per second of packet bodies, **73 percent of it the damage packet 167** (1,175 B per second); plus 2.4 relays per second of 39 bytes for each other player in range | computed from R2; measured datagram bytes of run 61b215 (two idle bots): 41.7 KB per 10 s for both directions together, i.e. about 2 KB per second per bot |
| R6.2 | Walking into new ground adds chunk data: 250 pieces of at most 1,000 bytes for the 13 x 13 chunks at login (193 KB); about 57 to 87 KB per 10 s while two bots crossed chunk borders | run 61b215 windows |
| R6.3 | Transport: 1,432 bytes per split piece, datagram at most 1,464 bytes (c2s) and 1,457 (s2c) | raknet-transport T7; run 61b215 size maxima |
| R6.4 | No rate limit, congestion window or send budget was found: the server sends whatever the timers say. A client that cannot keep up is not slowed; the transport resends reliable data up to 10 times and then drops the connection | raknet-transport; source only for the absence |

### R7 How a receiver follows remote characters (prediction, interpolation, snap)

This part needs a stock client watching another player and was not run; it is **source only** except where marked.

| R7 | Rule |
|---|---|
| R7.1 | A player update carries a **prediction**: kind 0 stand at the position, 1 move (position, move direction, speed, and a predicted travel of `distance` in 1/8 tile units, 1.2 times the movement of the last step scaled by the time delta), 2 follow the path to the given next point (two extra floats), 9 to 12 climbing up or down (ladder or not). The sender chooses 2 when it is path-finding, 1 when it moves and is not turning, a climb kind when climbing, else 0. A move is sent as kind 0 when the straight line to the predicted point is blocked |
| R7.2 | The receiver sets a target from the prediction. For kind 1 it advances a predicted position along the move direction and uses that as the target, so a remote player keeps walking for a moment after the last update. It then walks its own copy of the character toward the target with its normal movement code (path finder when blocked), at a speed that is 0.9 to 1.1 times the walking speed: `0.9 + 0.2 x smoothstep(0.9, 1.1, d_self / d_real)` where d_self is the distance from the copy to the target and d_real the distance from the reported position to the target (so it speeds up when behind and slows when ahead). No timestamps are used for position and nothing is interpolated between two updates |
| R7.3 | **Snap rules**, remote player: if the copy is more than 7 tiles from the reported position (and not in a seat or a sync-on-square state) it is teleported to the reported position; if it is more than 1 tile from it and the straight line is clear but the reported level is above the copy's or below the floor, it is teleported; a path-finding failure teleports it; | Source only |
| R7.4 | Remote zombies are walked toward the target point the same way (a "walk toward network" state): straight to the target when the line is clear on the same level, else straight to the owner's real position, else by the path finder to the real position. Remote animals are moved by interpolating their position over the update interval when the predicted travel is 1 to 10 units, and are teleported when 10 tiles or more from the reported place | Source only |
| R7.5 | A remote character whose network state machine times out is reset to idle; the time-out lengths were not established | source only |
| R7.6 | Vehicles: the receiver of a vehicle update keeps a history and renders the vehicle in the past by a buffer delay that the declarations give as 500 ms (history 800 ms, speed cap 10, delay tuning x2 to x8 at high ping); the vehicle constants were declared but not read by the code studied, so the delay actually used is not established. See sync-vehicles | source only, unresolved: QUESTIONS mp.repl.003 |
| R7.7 | Hits, damage and kills are not predicted by the receiver beyond the animation: the attacker's client decides a hit and the server checks it for range and rate (anti-cheat); the victim's client applies the damage from the packet. A vehicle hit on a character is held for 500 ms and a dead body for 5 s to wait for the matching packet from the other side | source only |

### R8 Desync cases and what the stock game does about them

Observed or read; each is a way the views of two peers can diverge. None is repaired by the protocol beyond what is stated.

| R8 | Case | Behaviour | Source |
|---|---|---|---|
| R8.1 | A missed unreliable update (zombie sync 48, animal 62, player 14) | not repeated; the reliable twin (49 once per 5 s, 61 once per 2 s) restates the state; player updates are reliable in practice (R2.20) so none is lost | run 197e8e, source |
| R8.2 | A missed one-shot event (object change, item add, door state) | reliable ordered channel, so not lost while connected; there is no periodic resync: a client that missed it (it was out of range, or the chunk was not loaded) stays wrong until it asks for the chunk's object state (216, which the client does when a chunk arrives) | source, cap12 (216 per chunk) |
| R8.3 | A player is out of range when something happens near it | the event is not delivered; the next chunk object state request after it comes back repairs object state, nothing repairs a missed transient | source |
| R8.4 | Zombies owned by a client that leaves | the zombie keeps its place; the server hands it to another player in range at its next ownership check (2 s) or leaves it frozen with no owner | simulation-ownership Z2, Z4 |
| R8.5 | Two owners during a hand-over | ownership changes are announced by the zombie list (45) to the new owner and the old one drops it at its next list | simulation-ownership Z4 |
| R8.6 | Frame-rate dependence | each client steps its world at its own frame rate; the server steps at 10 per second; clients therefore follow remote characters at different speeds (R7.2 speed factor) | docs/design/time-and-determinism.md |
| R8.7 | Position trust | the server accepts client positions and relays them, checking speed only (anti-cheat S) | simulation-ownership P1 |

### R9 Things the stock game does badly or inconsistently (observed; for the owner, no designs)

1. The damage packet (167) is 2,350 bytes every 2 seconds to every client even when nothing changed, 73 percent of an idle client's downstream (R6.1). The stats packets (168, 169, 171, 172, 170) are sent on fixed timers (0.5 to 2 s) whether or not a value changed.
2. The zombie list (45) is resent every 3 s although unchanged; the empty zombie synchronisation (48) is sent as a keep-alive every 3.8 s.
3. The unreliable player-update type (14) exists and is handled but is never sent; every player update is reliable ordered on channel 5, so one lost datagram delays all later updates of that player's channel.
4. Constants for interpolation delay and zombie teleport distance exist in the code base but are not used by the code that moves characters.
5. Relevance is a square and uses the receiver's last reported position, not the receiver's character position, so a player who is teleported by the server is relevant at the old place until its next update.
6. Every join announces the new player to all connections whatever their distance (R4.5).
7. The server never corrects a client position (R7.7, simulation-ownership P1).

### R11 Chunk streaming per player

Chunk data is client driven (packets 41 request list, 40 pieces, 216/215 object state; bodies in [packets-first-set](packets-first-set.md) P3). Measured on the
stock-client capture cap12 (31 request lists, 596 chunks, 828 pieces, 632,665 bytes of body):

| R11 | Rule | Source |
|---|---|---|
| R11.1 | The client asks for every chunk of the square of `view range` chunks around it (13 by 13 at the stock setting) that it does not hold, nearest first, in lists of at most 40 (body 184 to 804 bytes, median 264), one list per 0.12 s at most (bots). The stock client sent its lists in two bursts about 4 s apart at entry | cap12, tools/protocol/BOT.md |
| R11.2 | The server answers a request with 1 or more numbered pieces: body 24 bytes of header (request, piece count, piece index, total, offset, length) plus up to 1,000 data bytes; median piece body 824 bytes, maximum 1,024. A chunk takes 1.39 pieces on average (828 pieces for 596 chunks) | cap12 |
| R11.3 | Throughput: 85 and 173 pieces in two consecutive seconds (64 and 136 KB per second of body) for the first burst, 80 and 163 for the second; the server sends as fast as the requests arrive and no pacing timer was seen | cap12; source only for the absence of a pacing timer |
| R11.4 | A request the client no longer needs is cancelled with 42 (count, request numbers); the server drops queued ones. A request the server cannot serve yet is answered with 44 (count, request numbers) and the client asks again later | source only for 44 (not provoked); 42 accepted by the stock server (packets-misc) |
| R11.5 | The server holds the cells that a player can reach loaded (R1.8): new cells load within about 1.3 s of the player arriving and old cells unload within 3 s of the last relevant connection leaving. A chunk the client leaves is not announced to it (the client unloads by its own view square) | run c4aa63; the client part source only |
| R11.6 | When the player crosses into another chunk the client asks for the chunks that entered its square (as the bot does, modelled on the stock client); the number of pieces per row was not separately measured | tools/protocol/BOT.md |

### R10 Things not observed and why

Remote-character following (R7) and vehicle interpolation need a stock client with a second player; the stock-client lock was not taken. Admin visibility (R1.6, R1.7) needs roles. The animal relay radius (the same 60 tiles in the source) was not run. Packet loss behaviour is in [checksum-and-loss](checksum-and-loss.md).

## Ranges and edge cases

- The relevance test is on the last position the server heard from that connection; a bot or client that stops sending updates stays relevant at its last place.
- Very large jumps of a reported position are subject to the anti-cheat speed check; the relevance square moves with the first accepted update.
- Chunk streaming is request driven (client asks, server answers with chunk pieces): see login-handshake L and packets-first-set P3.

## Randomness

None in replication; ownership choices follow distance (simulation-ownership).

## Lua-visible API

`sendServerCommand(module, command, args)` (all clients), `sendServerCommand(player, module, command, args)` (one) and the position-based variant
(`sendServerCommandToRelevant`-style, clients for which the point is relevant, R1.2) are the Lua channel's addressing modes; see
lua-command-channel. `getOnlinePlayers()`, `isClient()`, `isServer()`, `getServerOptions()`; the debug mode of the server turns anti-cheat checks into log lines.

## Harness

`python3 tools/oracle/mp_replication.py [rates relevance zombies join leave]` (needs a free slot; about 90 s per phase), then
`python3 tests/oracle/multiplayer/replication/check_replication.py` which reads the newest golden file of each phase and checks R1.2 (cutoff between
63.5 and 64.5 tiles for view range 13, between 95 and 97 for 20, 62 and 66 for 12), R2.1 to R2.7 (periods within 2 percent) and R5.1. Stock-client
numbers (R2.20 to R2.27) are recomputed from `.local/captures/cap12` by `tests/oracle/multiplayer/replication/cap12_rates.py`.

## Not specified (open)

R7 (client-side following) and the vehicle delay (R7.6), admin relays (R1.6, R1.7), the animal relay radius (R1.5), the co-op connect area (R1.4), and the effect of a high ping on any of the above.
