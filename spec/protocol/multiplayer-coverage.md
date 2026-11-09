# Multiplayer research: coverage and completeness argument

Written 2026-11-08 by the coordinator of the multiplayer research (spec writer, Track C output). Machine-readable per-id table: [packet-coverage.tsv](packet-coverage.tsv);
ledger rows: `spec/ledger/protocol.tsv` (per packet, updated in place) and `spec/ledger/multiplayer.tsv` (behaviours). Capability and handler per id:
[packet-capabilities.tsv](packet-capabilities.tsv).

## Packet ids with and without a specification

| Status of an id (best of its ledger rows) | Before (2026-11-07 morning) | After |
|---|---|---|
| verified or implemented (layout and rules written, oracle or capture confirmed) | 77 | 235 |
| specified (written, partly confirmed) | 0 | 15 |
| source-only (layout and rules written from the game source, not reproduced; the reason is in the row) | 0 | 53 |
| unspecified | 226 | 0 |

"Verified" means the row's own checker or run confirmed the layout and the main rule; deeper rules inside a verified id can still be marked source-only in their spec section.
Ids still source-only: 28, 44, 50, 52, 54, 56, 57, 58, 59, 65, 66, 67, 89, 90, 92, 93, 98, 99, 111, 123, 124, 128, 131, 133, 138, 141, 150, 160, 161, 162, 163, 164, 165, 166, 173, 174, 175, 176, 182, 189, 190, 196, 202, 206, 212, 219, 226, 237, 242, 243, 296, 300, 302. No id is left without a spec.

## Files of the multiplayer research

Wire and rules by area: [chat](chat.md), [factions-safehouses](factions-safehouses.md), [pvp](pvp.md), [accounts-and-access](accounts-and-access.md), [admin-tools](admin-tools.md),
[admin-commands](admin-commands.md), [sync-items](sync-items.md), [sync-world-objects](sync-world-objects.md), [sync-vehicles](sync-vehicles.md), [sync-animals](sync-animals.md),
[corpses-and-bodies-mp](corpses-and-bodies-mp.md), [sync-world](sync-world.md), [sync-player](sync-player.md), [lua-command-channel](lua-command-channel.md),
[packets-misc](packets-misc.md), [replication](replication.md), [server-persistence](server-persistence.md). Earlier: transport, handshake, envelope, first and second sets, ownership, anti-cheat.

## Searches and reads per area (from each area's inventory)

#### Area: accounts

### Completeness argument: area "access", accounts and access (spec/protocol/accounts-and-access.md)

## Packet ids covered
- With oracle confirmation (seen on the wire from the stock server or accepted from a bot with the effect observed): 8, 9, 10, 11, 12, 102, 105, 108, 115, 116, 232, 259, 260.
- Source only: none of these ids is source only as a whole; parts are: actions 4 to 7 of 232 (A8.3), the stage-2 body of 8, the Steam paths of 102 (`AccessDenied` Steam, `UnknownUsername` on a Steam server, `MaxAccountsReached`, `Server is too busy.`).
- Ids 220 to 241 and 255 to 258 are in admin-tools.md (inventory in frag/admin).

## Oracle runs (all on the stock server, debug off, nosteam)
- `20261108T040108Z-551e15` (first pass; a script bug left `Open` false; refusals, coop, ping, google, idle (kick at 120.3 s), quit partly valid), `20261108T040615Z-61730f` (main pass: refusals 17 cases, whitelist, kick/ban/IP ban (client socket on 127.0.0.2), reconnect, safe quit, ping, second factor, admin packets, death, quit), follow-up run `20261108T042709Z-cdeeac` (full server with MaxPlayers 1, ping limit refusal `Ping`, connection-attempt timeout 20.2 s, extra-info relay, user-sent 227/223 kicks, tickets by a plain user, quit packet 108), command battery `.local/golden/multiplayer/commands/golden.jsonl`.
- Captures `.local/captures/net-20261108T040108Z-551e15` and `net-20261108T040615Z-61730f`: `python3 tools/protocol/roundtrip.py <dir> --show-errors` reports 0 mismatches and no errors for the ids above after the codec fix.
- Tools: `tools/oracle/mp_access_run.py`, `tools/protocol/mp_codecs/access.py`, checker `tests/oracle/multiplayer/access/check_access.py`.

- Search commands are not reproduced in this file because they name classes of the decompiled game; each area's list is in the repository-local notes `.local/mp/frag/<area>/inventory.md`. Every search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua, by packet name, option name, command name and Lua module name.
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- Full reads of the login, queue, database, ban, kick, anti-cheat player-update and ping-manager classes listed in provenance.

## Lua API searches
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)

## Not covered and why
- Steam: login with Steam ids, ownership checks (`authOwner`), Steam server keys and tags, lobby and relay, Steam id bans: needs Steam; documented from source (A8.3, A13).
- The login queue with `LoginQueueEnabled` true: not run (needs several concurrent loading clients); rules are source only (A5.3, A5.4).
- Spawn-point drawing and the `SafehouseAllowRespawn` / `WithPlayer` branches of character creation (A10.1): not run; the cap12 and bot placements follow the SpawnPoint rule only.
- Discord bridge, public server list web calls (`Public` true): need the network.
- The ping-limit numbers (20 of 60 samples, 60 s grace): loopback ping cannot be raised; the login-time check was provoked with a limit of 1 ms and answered `Ping`.
- `DropOffWhiteListAfterDeath` true: not run.

## Checker result
- tests/oracle/multiplayer/access/check_access.py: 18 items (15 refusal strings, 2 accepted names, the role table), 0 differ (fresh server, run 2026-11-07).

#### Area: admin

### Completeness argument: area "access", admin tools (spec/protocol/admin-tools.md)

## Packet ids covered
- With oracle confirmation: 220, 221, 222 (s2c layout from cap12; c2s flag chain from source, relay and kick in the follow-up run), 223, 224, 225, 227, 228, 230, 231, 233, 234, 235, 236, 238, 239, 240, 241, 255, 256, 257, 258 (259, 260 and 232 are in frag/accounts).
- Source only: 226 (inventory manager update item: needs a saved item body), 237 (roles edit: layout from source, never sent), the Steam-id actions of 232.
- Not covered: 229 (pvp events; people area).

## Oracle runs
- `20261108T040615Z-61730f` (scenarios admin_packets up to the 222 step, which failed on a missing codec; kick_ban, death) and the follow-up `20261108T042709Z-cdeeac` (admin_extra: 222 relay, a plain user sending 222, 227, 223 and 255/257). Role table and network user list captured from the server's own packets 235 and 228 (round trip equal). DB dumps after each 231 action (whitelist rows, userlog, tickets).
- Tools: `tools/oracle/mp_access_run.py`, `tools/protocol/mp_codecs/access.py`; checker `tests/oracle/multiplayer/access/check_access.py` (role table).

## Source searches
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- Lua: `media/lua/client/ISUI/AdminPanel/*.lua` (ISAdminPanelUI, ISUsersList: button to capability map).

## Not covered and why
- UI behaviour of the panels (needs the stock client under gamescope); only the packet-level behaviour and the capability gating are specified.
- Effect of each cheat flag on the client; the item save bytes inside 220 and 226; Steam-id bans; roles editing on the wire.

#### Area: animals

## animals inventory (spec/protocol/sync-animals.md)
Packets owned: 58 to 67, 160 to 162 (server to client; layouts also in pvp.md P11), 166 (vehicle hits animal, sync-vehicles VE5).
With oracle confirmation (genuine bytes re-encode): 60 (the record), 61 (296 server, 213 client), 62 (5,532), 64 (2, a killed cow). Accepted by the stock server and relayed: 63. Source only: 58, 59 (never sent), 65, 66, 67, 160, 161, 162.
Oracle: run 20261108T043608Z-1713f4 phase animals (8 animals, ladder, 168 hens, request, event, tracks request, kill, admin add and remove, plain refusal, late joiner); captures: tools/oracle/mp_cap_samples.py over .local/captures/* (4,751 packets).
Not covered: tracks (65 to 67; no tracks in the scratch world), hutch internals beyond the 197 body (objects agent O6.11), milk and wool flag set (setMilkQuantity on a cow gave no flag 32: the cow was not lactating), eggs, animals carried as items (location 3), butcher hook (location 4), animal attacks (160 to 162 need a hostile animal), the optional field thresholds by Husbandry skill, trailer loading commands (58 types 1 to 4).

#### Area: chat

## chat inventory (spec/protocol/chat.md)
Packet ids covered with oracle confirmation (run 20261108T040318Z-a7ba72 and older chat runs): 269, 270, 271, 272, 273, 274, 275, 276 (role change), 277, 278, 213, 112, 109, 113 (commands).
Covered source only: 206 (layout; not provoked), radio tail of 272/273, Discord bridge.
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
Not covered: voice chat; the radio packets 292-297; client rendering details (bubble layout, fade timing). Two admin accounts (admin chat delivery between members) not exercised (question mp.people.005).
Ids read but not owned: 255 (ticket, access spec; used to provoke 109), 113 (command carrier, partly specified in anti-cheat.md).

Runs: C-run 20261108T040318Z-a7ba72 (tools/oracle/mp_people_chat.py), V-run 20261108T041028Z-3726cc (ChatStreams and BadWordPolicy=2, see pvp), S-run (faction chat). Checker: tests/oracle/multiplayer/people/check_people.py.

#### Area: commands

### Completeness argument: area "access", server commands (spec/protocol/admin-commands.md)

## Commands covered
- All 67 command classes / 76 names of the command table (`CommandBase` list, `spec/protocol/admin-commands.tsv`): 72 enabled names, 4 disabled (connections, list as an alias of connections, addalltowhitelist, addusertowhitelist).
- Run on the stock server and recorded in `.local/golden/multiplayer/commands/golden.jsonl` (597 rows): console cases for every enabled command with valid and invalid arguments, the same commands as the admin account in chat, as a plain user (rights text), RCON (auth, 9 commands), and the permission matrix (6 roles x 48 probes). Groups: help, unknown, info, users, bans, players, teleport, world, horde, options, safehouse, chat_admin, chat_user, rcon, bans2, quoting, kick, extra, matrix.
- Run twice: first full record (`.local/mp/commands_record1.log`), then the follow-up groups safehouse, bans2, quoting, kick, extra (`commands_record2.log`). The follow-up run also re-ran the matrix with the probe account kicked, so the matrix rows were restored from the first run's log (20 rows keep only the start of a long answer).
- Not run to success (source only): `alarm` inside a building, `reloadalllua`, `quit` (its effect, packet 108, was seen by the access run), `banid` / `unbanid` on a Steam server, `chopper` timing, `addxp ... -true` numbers.

- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- Translation keys UI_ServerOptionDesc_* and the two command error keys were read from `media/lua/shared/Translate/EN/UI.json`.

## Not covered and why
- Discord command bridge (needs the network).
- Behaviour of effects whose spec belongs to other areas (weather, vehicles, zombies): the commands' answers are specified, the world effects only by name.

## Checker result
- tests/oracle/multiplayer/commands/commands_run.py --check: 33 cases (groups help, unknown, info, rcon), 0 differ (fresh server, run 2026-11-07).

#### Area: factions

## factions-safehouses inventory (spec/protocol/factions-safehouses.md)
Packet ids owned: 245-254, 261-268, 279-288, 35-37, 24 (stream). 255-260 (tickets, banned lists) belong to the access/admin spec and were not covered.
Oracle-confirmed ids (runs 20261108T041602Z-9132b1 and 20261108T041917Z-9fbe26, tool tools/oracle/mp_people_social.py): 245-254, 261-266, 267-268 (claim, accept, cancel, unanswered timeline with WarStartDelay/WarDuration 60), 279-288 (except the owner-changed edge cases listed in the spec), 35-37, 24 (first two updates), 110 faction/zone section. Source only: SafehouseAllowLoot/Fire/Respawn effects, safehouse removal by SafeHouseRemovalTime, owner change to a faction-less non-member (faction), faction chat close after rename, duplicate-item trade quirk, tag colour clamp (partly observed), claim test conditions other than inside/outside the building.
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
Not covered: designation zones (fourth list of 110), safehouse-related loot respawn and sledgehammer rules (objects spec), saved-item format in 264, persistence file layout (replication spec).

#### Area: items

### Completeness argument: area items (spec/protocol/sync-items.md), 2026-11-07

Packet ids covered (layout + rules), with oracle confirmation (run 20261108T041514Z-5f620f, first full run 20261108T040339Z-37f647, earlier anti-cheat T runs, captures):
120 (T1-T5, 25 packets), 125, 126, 127, 129, 132, 135, 136, 140, 142, 143, 149, 130, 139 (admin), 151, 134 (cap12 + desk in the run), 137 and 122 (accept and reject), client send paths of 130, 139, 126 by an ordinary player (capability kick).
Covered from source only (no trigger available to a bot or not driven): 121 (effect), 123, 124, 128, 131 (head observed in 33 packets), 133, 138, 141, 150, 300; 122 argument codes above 8.
Not covered here: 145-148 (world-sync agent), 152 and above (people), 144 and 193-219, 242-244, 301, 302 are in the world-objects spec.
Cross-references used instead of duplicating: container reference (packets-second-set I1), transaction layout (I2), item bytes (spec/save/item-records.md), corpse record (spec/save/corpses.md), relevance (replication R1), capability violations (anti-cheat K).

- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- each packet class read in full (paths in .local/class-e-reads/mp-objects-2026-11-08.txt);
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
Oracle runs: tools/oracle/mp_objects_run.py (three runs: an aborted first attempt, a second that was cut short by a capability kick of the test bot, the final run; see the spec).
Not covered and why: the fluid container save and the map item (symbols) save (not specified in any save spec yet); the animal item; argument type codes of timed actions above 8 (need a stock client); item distributions and loot tables (a separate sim spec).

#### Area: luachannel

### Inventory: Lua command channel and mod data (spec/protocol/lua-command-channel.md), spec writer 2026-11-07

Packet ids covered: 198, 144 (command side), 113 (cross reference), 145, 146, 147, 148, 150, 199 (cross reference), 208. Wire layouts re-encoded byte for byte over captures: 198 (c2s 41), 144 (3,349 s2c, 78 c2s), 199 (6,895), 208 (701), 113 (422); measured in runs 20261108T043559Z-3f18ff and 20261108T044339Z-89f00f: 198 both ways with hook, 147, 148, 145 both ways, 208 event. From source only: 146, 150, the vehicle.remove gate, the command filter log, the sendClientCommand local call on the server.

- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
Not covered: item (type 4) and dead-body (type 6) values in tables, the global object sub-protocol (objects area), behaviour of strings over 32,767 bytes on a stock client, command rate limits.

#### Area: player

### Inventory: player sync (spec/protocol/sync-player.md), spec writer 2026-11-07

Packet ids covered: 14, 15, 16, 17, 18, 19, 20, 21, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 38, 209, 210, 187 (cross reference). Seen on the wire and re-encoded byte for byte: 16, 17, 18, 19, 21, 25, 34, 209, 210, 187; measured with bots in run 20261108T044339Z-89f00f: 14, 15, 16, 17, 18, 19 (after 33), 20, 26 (relay and repeat), 27, 29 to 32, 33, 209, 210, 187; not provoked: 28 (server-originated, no Lua entry), 38 effect (accepted, no reply).

Not covered: voice chat frames (needs microphone), UI triggers of 16/17/18 on a stock client, the saves inside 28 and 27(-1), the item visual list entries and body visual entries (never captured).

#### Area: pvp

## pvp inventory (spec/protocol/pvp.md)
Packet ids owned: 22, 23, 24, 25, 35-37, 52, 53, 54, 56, 57, 89, 152-166 (rules, uncovered variants), 173-176, 195, 206 (specified in chat.md C12), 213 (chat.md), 229, 298.
Runs: V-run 20261108T041028Z-3726cc (safety, hits, zones, log, 298, options), D-run 20261108T042547Z-c3fcb6 (death, announcements), plus S-run for 35-37 and 24 (factions-safehouses.md). Oracle-confirmed layouts: 22, 53, 25 (genuine server output in the captures net-20261106T044810Z-ae218e etc., byte-exact decode of the head), 23 (28 + 36 genuine packets), 152/159 (older runs); plus the run tool mp_people_pvp.py for 23, 195, 229, 298, 152 acceptance. Source only: 24 update stream bytes beyond the first observed, 52, 54, 56, 57, 89, 160-166, 173-176 layouts (codecs written and round-trip tested on synthetic bodies only).
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
Not covered: exact hit chance roll, wound-type tables, the animal death packet, reanimated player bodies, vehicle physics, client-side hit reaction prediction.

Ids read but not owned: 113 (carrier of slash commands, anti-cheat.md/admin-commands.md), 255-260 (tickets, admin-tools.md), 292-297 (radio), 110 (meta data, packets-second-set.md M4 and factions-safehouses.md S0.4).
Known gaps: 22 not delivered to a staff bot standing near (question mp.people.015); reload-options forcing of safeties not run; delayed disconnect, respawn order, vehicle/animal hits, glass, slow factor, stagger/thump/fall/smash window only from source.

#### Area: replication

### Inventory: replication and persistence (coordinator)

Packet ids with a section in replication.md (periodic or relay behaviour, not layouts): 13, 14 (R2.20, R3.1 to R3.2), 45, 48, 49 (R2.7, R2.8), 61, 62 (R2.9), 70 (R2.10), 105 (R5.1), 106, 167 to 172, 192, 197 (R2),
7, 19, 87, 100, 188, 191, 110, 39, 187 (R4 join sequence), 15 (R3.3), 216 (R8.2), 46, 51, 297 (R2.21 to R2.27).
With oracle: 13, 45, 48, 49, 105, 106, 167 to 172, 192, 197, 7, 19, 87, 70 (rate only).
Source only: 14 relay, 15, 61 per-animal timers, 62 per-animal timers, 118, 116, 186 periods.
`predictionType`; `VEHICLE_BUFFER_DELAY_MS|ZOMBIE_UPDATE_INFO_BUNCH_RATE_MS|...` (to find which NetworkAIParams constants are used: the zombie and vehicle ones are not);
`LootRespawn`; `ClientServerMap`/`ServerMap` cell loading; GameServer player-connect path.
Not covered: the content of the client-side following in a live run (needs the stock client), admin visibility, the 60-tile relay of owned-zombie and animal reports, loss behaviour of
relays, periodic world saves in time, BackupsPeriod, loot respawn timing.

#### Area: vehicles

## vehicles, animals, corpses inventory (spec/protocol/sync-vehicles.md, sync-animals.md, corpses-and-bodies-mp.md)
Packet ids owned and covered: 58-67 (animals), 68-86 (vehicles), 88 (helicopter), 92 (burn corpse), 97 (eat body), 160-162, 164-166 (hits; layouts shared with pvp.md P11, which registers the same codecs in people.py).
With oracle confirmation (genuine bytes re-encoded by tools/protocol/mp_codecs/{vehicles,animals}.py): 61 (216 server, 213 client), 62 (4,322), 68 (522 stock-client requests), 69 (7), 70 (42,626), 71 and 72 (the relays of the bot packets, 14 + 40), 73 (2), 75 (706), 76 (13), 84 (2), 86 (108), 88 (753), plus 81/82/83 relay behaviour.
Server output seen in V1/V3 and re-encoded: 74 (2), 78 (1), 80 (1), 85 (4), 83 (2), 97 (4, relay of the bot's packet). Accepted by the stock server, bot-built: 77, 79, 97, 164 and 165 (both refused by the anti-cheat checks, see the spec). Source only: 92, 160-162 and 166 (people.py codecs), the animal ids of the other file.
Not owned but read: 22, 53 (pvp.md P9), 131, 133 (sync-items K27), 100 (time sync used for the physics clock), 122 (timed actions), 198 (Lua command channel), 200 (object change kinds 29, 32, 33, 35), 197 (hutch body O6.11).

Source searches (class E), commands:
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
Oracle runs: V1 20261108T040745Z-96a08a, V2 20261108T042654Z-7186fe, V3 20261108T043608Z-1713f4 (tools/oracle/mp_vehicles_run.py; golden files .local/golden/multiplayer/vehicles/). The run script was started three times because the first id lookup of V2 failed (a partial result is kept for the chopper phase) and one orphaned server of a killed attempt was removed by its process group.
Capture searches: tools/oracle/mp_cap_samples.py over every .local/captures/* for the owned ids (41,852 vehicle-range and 4,751 animal-range packets).

Not covered, and why:
- The stock client's physics send rates, interpolation and collide logic on the client: needs a stock client with a driving player (lock .local/client.lock not taken); source only.
- Tracks (65, 66, 67): no tracks in the scratch world; source layout only.
- Animal ownership 59: never sent; hutch internals beyond the sync body (objects agent O6.11); eggs and milk behaviour rules (animals ledger rows, behaviour not wire).
- Reanimation flow with an infected player and real game time (needs hours or sandbox changes and an infected character); source only.
- Vehicle damage numbers of hits (physics spec); key and alarm rules (behaviour rows of the vehicles area).
- Hosted (listen) games.

#### Area: world-objects

### Completeness argument: area world-objects (spec/protocol/sync-world-objects.md + the lua-commands tsv), 2026-11-07

Packet ids covered: 130, 144, 193, 194, 196, 197, 199, 200, 201, 203, 204, 205, 207, 211, 212, 214, 215, 216, 219, 242, 243, 244, 301, 302; 139 and 142 are in the items spec (cross-referenced).
With oracle or capture confirmation: 130, 144 (captured 238 + 26), 193, 194, 197 (door, window, curtain, light switch, stove, hutch), 199, 200 (name, sprite), 201 (hundreds captured), 203, 204, 205, 207, 211, 214, 215/216, 244 (added zone form), 301 (full sync, fluid container component).
Source only: 196, 212, 219, 242, 243, 302, 301 other components, 197 generator/barricade/thumpable/butcher hook/charger bodies, 200 changes other than name and sprite.
Not covered: vehicles, animals, zombies, players inside these packets (other areas); 145-148 and 198 (world-sync agent); 195 non-PvP zone sync (people/access); generator electricity rules and water clocks (simulation).

- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
Oracle: tools/oracle/mp_objects_run.py; checker tests/oracle/multiplayer/objects/check_objects.py; codec tools/protocol/mp_codecs/objects.py.
Not covered and why: per-component sync data (301), fluid container and durability saves, iso region flag bits, thumpable/generator/barricade bodies (need placed objects), hutch egg lists.

#### Area: world

### Inventory: world, player and Lua-channel packets (spec writer, 2026-11-07)

## Specs written
spec/protocol/sync-world.md, spec/protocol/sync-player.md, spec/protocol/lua-command-channel.md.

## Packet ids covered
Owned ids: 14-21, 25-34, 38, 100, 101, 103, 104, 106, 107, 110, 111, 113, 114, 118, 119, 145-148, 150, 177-192, 208-210, 217, 218, 289-297, 299.
- Wire layout confirmed by genuine server output and re-encoded byte for byte (tests/oracle/multiplayer/world/roundtrip_check.py, all captures in .local/captures): 16, 17, 18, 19, 21, 25, 34, 100, 101, 106, 107 (inside the connection details), 110 (head), 114, 118, 177, 180, 181, 183, 185, 187, 188, 191 (kind 0), 192, 198, 199, 209, 210, 218, 292, 294, 295, 297, 144, 113, 208.
- Client forms accepted by the stock server in the experiment runs (tools/oracle/mp_world_run.py): see the rx rows of the run named in the ledger notes.
- Layout from source only (no packet seen): 15 (body trivial), 20, 26, 27, 28, 29 to 33, 38, 103, 104, 111, 119, 145 to 148, 150, 178, 179, 182, 184, 186, 189, 190, 191 kinds 1 to 7, 217, 289 to 291, 293 (seen c2s only), 296, 299.
Not covered: none of the owned ids was left without a layout line; 19's item save and 25's item save are opaque (sync-items.md); the saves inside 28 (traits, body damage, fitness), 27 (-1: nutrition), 110 lists.

## Source searches run (class E, ../pzr-reference/pz/out/zombie)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)

## Lua API searches (shipped media/lua, oracle install)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)
- (search commands omitted from this file because they name classes of the decompiled game; they are in the area's inventory fragment, repository-local notes `.local/mp/frag/<area>/inventory.md`; each search was a text search over the decompiled network, command, chat and Lua-binding sources and over the shipped Lua for the packet's name, its option names and its Lua command module names.)

## Not covered and why
- Voice chat (needs microphone and a stock client) and the voice transport.
- The Steam workshop handshake (Steam only).
- Stock-client reactions: client clock after 101, reaction to the short 182, UI triggers of 16/17/18, the double scaling.
- Game time block, erosion config, global object initial state, world dictionary inside the connection details (L4.13; only the game time block was identified, not specified byte by byte).
- Radio script scheduling (what is broadcast when), weather interference text algorithm.
- Throughput limits of the command channel; strings above 32,767 bytes.


## What was not covered, and why (whole project)

- Anything that needs the stock client: the receiver's following of remote characters, snap and interpolation numbers, vehicle interpolation delay, client rendering of chat, voice, UI-driven packets.
  The client's terms-of-service opt-in (`--accept-tos`) is the owner's decision and was not passed.
- Steam: logins with Steam ids, Steam bans, the workshop download handshake, the server list through Steam (the dedicated server was run with -nosteam).
- Long-duration rules: periodic saves, backup period, loot respawn at the real hour, base removal times.
- Co-op (split-screen) joins, Discord bridge, two administrators at once.
- Registry rows for the copy-or-fix quirks the specs found (see QUESTIONS entries mp.*): none were filed; the owner decides which to copy and which to fix.
