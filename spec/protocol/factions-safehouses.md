# Factions, safehouses, war and player trading

Ledger ids: net.packet.245 to net.packet.254 (faction), net.packet.261 to net.packet.266 (trading), net.packet.267.war-state-sync, net.packet.268.war-sync, net.packet.279 to net.packet.288 (safehouse), net.packet.035 to net.packet.037 (medical check), net.packet.024.body-damage-update, mp.people.faction.001 to 003, mp.people.safehouse.001 to 003, mp.people.war.001, mp.people.trade.001
Tier: exact (wire layouts and rules)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: spec/PROVENANCE.md, entry "spec/protocol/factions-safehouses.md"

Evidence: bot runs on the stock dedicated server in debug mode (tool `tools/oracle/mp_people_social.py`, results `.local/golden/multiplayer/people/social-*.jsonl`, run ids `S-run` = 20261108T041602Z-9132b1 for factions, trading, medical checks and late joiners, and 20261108T041917Z-9fbe26 for safehouses and war). A packet the bot built was accepted by
the stock server when it had the expected effect; packets the server wrote are genuine server output. Codecs: `tools/protocol/mp_codecs/people.py`. Rules marked **source only** were read from the decompiled game (class E) and not observed. Primitive types:
[game-packet-envelope](game-packet-envelope.md) E2 to E4. Chat membership effects: [chat](chat.md) C1.6. Hit and safety rules that use faction or safehouse data: [pvp](pvp.md). Ticket packets 255 to 260 are in [admin-tools](admin-tools.md); the world-save files that hold factions and safehouses are in [server-persistence](server-persistence.md); relevance ranges in [replication](replication.md).

## Behaviour

A faction is a named group of players with one owner, optional members and an optional tag that is shown before the names of its members. A safehouse is a rectangular area (a building plus a margin, or an area an administrator draws) owned by one player, with members.
Both lists live on the server and are pushed to every client: whole-object syncs for factions (253) and safehouses (288), plus a full dump in the meta-data packet (110) to a joining client. The client never changes its own copy first: it asks (a request packet) and waits for the server's sync.
The server checks each request and, when it is invalid, ignores it without answering (the sender gets nothing back; on a normal server certain safehouse violations also kick the sender, see S0). Invites are two-step: the owner asks, the server forwards to the invited player, the invited player answers, the server applies.
War is a timed state machine between a player who wants to attack a safehouse and the safehouse's owner. Trading is a two-player window with an offer list on each side and a seal-and-finalize handshake; the server moves the items.

## Wire layouts

All numbers big endian; strings as in E2.7. "Player (local)" is the sender's local player index (i16, 0 for a single player) when a client sends, and the player's online id (i16) when the server sends. "Online id" is the server's id for a player.

### Factions (packet ids 245 to 254; all reliable, priority high, channel 0; 254 low priority)

| Id | Name | Direction | Body |
|---|---|---|---|
| 252 | faction create | c2s | title string, owner username string |
| 245 | faction invite | c2s and s2c | faction name string, host (inviting player) string, invited player string |
| 246 | faction accept | c2s and s2c | faction name, host, invited, accepted (bool) |
| 247 | faction remove member | c2s | faction name, member username |
| 248 | faction change owner | c2s | faction name, new owner username |
| 249 | faction change tag | c2s | faction name, tag block (see below) |
| 250 | faction change title | c2s and s2c | faction name (the old name), new title string |
| 251 | faction disband | c2s and s2c | faction name |
| 253 | faction sync | s2c | title string, owner string, member count i16, that many member strings, tag block |
| 254 | faction stats | c2s and s2c | player (i16, local from a client, online id from the server), show tag (bool), faction PvP (bool) |

Tag block: a bool "has tag"; if 1: tag string, colour i32 (alpha-blue-green-red order in memory, i.e. 0xAABBGGRR: red is the low byte; sent as a signed i32). The owner is not in the member list of 253; the owner field names it.
**Oracle** `S-run`: 252, 245, 246, 247, 248, 249, 250, 251, 253 and 254 accepted and answered as described (see the rule ids below).

### Safehouses and safezones (279 to 288)

A safehouse is named on the wire by its online id, an i32 computed from its north-west corner: `(x + y) * (x + y + 1) / 2 + x` (so two safehouses never share a corner). A safehouse has a title that is not unique-checked and an internal text id that is not on the wire.

| Id | Name | Direction | Body |
|---|---|---|---|
| 286 | safehouse claim | c2s | player (local, i16), title string, a position inside the building (x f32, y f32, z f32) |
| 287 | safezone claim | c2s | owner player (online id, i16), title string, x i32, y i32, width i32, height i32 (needs the "set up safehouses" capability) |
| 279 | safehouse invite | c2s and s2c | safehouse id i32, invited username string, host (inviting owner) string |
| 280 | safehouse accept | c2s and s2c | safehouse id, invited username, host, accepted (bool) |
| 281 | safehouse change member | c2s | safehouse id, member username (the member to remove) |
| 282 | safehouse change owner | c2s | safehouse id, new owner username |
| 283 | safehouse change respawn | c2s | safehouse id, username, respawn flag (bool: 1 puts the player on the respawn list, 0 removes) |
| 284 | safehouse change title | c2s | safehouse id, title string |
| 285 | safehouse release | c2s and s2c | safehouse id |
| 288 | safehouse sync | s2c | title string, owner string, member count i16 + members, x i32, y i32, width i32, height i32, hit points i32, respawn count i16 + usernames |

In 288 the owner is not in the member list; the respawn list holds the members who respawn there. The world area of a safehouse is `x .. x+width-1` by `y .. y+height-1` on every floor.
Safehouse saves (inside 110 and in the world save): x, y, w, h (i32 each), owner string, hit points i32, member count i32 + strings, last visited i64 (milliseconds), title string, created i64 (milliseconds), location string (the name of the nearest spawn region), respawn count i32 + strings.

### War (267, 268)

| Id | Name | Direction | Body |
|---|---|---|---|
| 267 | war state sync | c2s | safehouse id i32, attacker username string, state i32 |
| 268 | war sync | s2c | safehouse id i32, attacker string, state i32, timestamp i64 (server clock milliseconds) |

States: 0 ended, 1 started, 2 blocked, 3 refused, 4 claimed, 5 accepted, 6 canceled.

### Trading and medical checks (261 to 266, 35 to 37, 24)

261 request trading, 262 accept trading, 263 reject trading, 35 request medical check, 36 accept medical check, 37 reject medical check: sender player (i16: local index from a client, online id from the server), other player (i16 online id).
264 trading add item: sender, other, then c2s item id (i32); s2c a saved item with its size (item save, not specified). 265 trading remove item: sender, other, item id (i32), both directions.
266 trading state: sender, other, state (u8: 0 window closed, 1 deal sealed, 2 deal unsealed, 3 deal finalized). For the server's own messages the sender field is the player the message is "from" (the other trader).
24 body damage update: type (u8: 0 start, 1 stop, 2 update), viewing player (i16), viewed player (i16); for type 2 a byte stream (S12).

## Rules

### Common (S0)

- **S0.1 Invalid requests are ignored.** A request that fails a check below is dropped: no reply, no relay, nothing changes (**oracle** `S-run`, the "ignored" rows). The checks are made on parse (consistency) and then by a per-family check ("anti-cheat");
  a failed safehouse check on a normal server counts as a violation of the safehouse family (limit 1) and kicks the sender at the first one ([anti-cheat](anti-cheat.md) K1 to K3: the options `AntiCheatSafeHouse` default 2 = kick); a server in debug mode only logs it.
  Faction checks are not anti-cheat violations: the packet is dropped and a log line is written (debug level), no counter, no kick.
- **S0.2 The sender must hold the capability.** All of these packets need only the login capability, except 287 (set up safehouses), which a plain player may not send (it counts as a capability violation: logged, kick at once on a normal server). Staff with the capability "faction cheat" bypass the faction ownership checks; staff with "set up safehouses" bypass the safehouse ownership checks (**source only** for the bypass).
- **S0.3 Sync to everyone.** After every accepted change the server sends the full object to **all** fully connected clients (253 for a faction, 288 for a safehouse), including the sender and clients that are far away (**oracle** `S-run`). A client that does not know the object creates it, otherwise it replaces name, owner and members.
- **S0.4 Late joiners.** A client that logs in later gets all safehouses, all non-PvP zones, all factions (and designation zones) in the meta-data packet 110 ([packets-second-set](packets-second-set.md) M4): four counts (i32) in the order safehouses, non-PvP zones, factions, designation zones, each followed by that many saves. A faction save is: name string, owner string,
  member count i32, tag flag (u8), [tag string, red f32, green f32, blue f32], members. Wars are not in 110: the server sends 268 for each war record to the player at login (**source only**). Pending invites are never sent to a late joiner (they are kept only on the server and lost with it).
  **Oracle** `S-run`, `late_joiner_meta`: the late joiner's 110 held both factions with owner, tag, colour (floats) and members, and one designation zone; the joiner got five chat joins (no faction chat) and no 253.
- **S0.5 Persistence.** Factions and safehouses are saved with the world (the formats above and S4 / F) and restored at start; a restored faction or safehouse recreates its chat. A restored faction without a tag gets a fresh random tag colour (each channel uniform in 0.3 to 1.0). Persistence mechanics: [server-persistence](server-persistence.md).

### Factions (F)

Options: `Faction` (default true) switches creation off (the request is still processed for staff), `FactionDaySurvivedToCreate` (default 0; whole days of survival needed to create), `FactionPlayersRequiredForTag` (default 1).

- **F1 Create (252).** Accepted when: the title is not empty, 3 to 15 characters long (counted in UTF-16 units) and no faction has exactly that name (case sensitive); the owner name is not empty; the named player is online; the named player is in no faction (owner or member) unless the sender has the "faction cheat" capability;
  the faction option is on and the named player has survived `FactionDaySurvivedToCreate` days (the player's hours survived at least days x 24; 0 means no limit) or the sender has the capability. **The sender need not be the named player**: a client may create a faction for another online player, who becomes its owner (**oracle** `S-run`: "create for another player").
  Effect: new faction (owner as given, no tag, random tag colour with each channel uniform in 0.3..1.0), 253 to everyone, faction chat created with the owner as member ([chat](chat.md) C1.6). Refused cases dropped: empty title, 2 characters, 16 characters, duplicate name, owner already in a faction (**oracle**).
- **F2 Invite (245).** Needs: faction exists; host and invited names not empty; the sender's connection owns the faction's owner (or has the capability); the invited player is not already in any faction. The server remembers the invite on the faction and sends the same packet to the invited player only (**oracle**).
  The invited name is looked up as a player name (online or not is not checked for storage; the forward goes only to an online player). Re-inviting is allowed. Invites are not limited in number and do not expire.
- **F3 Accept or decline (246).** Needs: faction exists; the sender's connection owns the invited player (or has the capability); the invited player is in no faction; the faction has an invite for that player. A decline (accepted 0) removes the invite and relays 246 (with 0) to everybody and sends 253;
  an accept additionally adds the player to the faction. The server then sends 253 to everyone and 246 to all fully connected clients (not only the invited player), and syncs the faction chat (the new member gets 270 and 275). Without an invite, for another player's name, or when already in a faction: ignored (**oracle**). The client adds the player to its list on 246 only when it was an accept.
- **F4 Remove member (247).** Needs: faction exists, name not empty; the named player is in this faction and is not its owner; the sender is the owner, or the named player himself, or has the capability. Effect: member removed, 253 to all, faction chat membership synced (the removed player gets 271). The owner cannot be removed (disband instead) (**oracle**).
- **F5 Change owner (248).** Needs: faction exists, name not empty; the named player is online and may create a faction (F1's survival rule and option); is not already the owner; is in no faction or is a member of this one; the sender is the current owner or has the capability.
  A member can be made owner (**oracle** `S-run`: 253 with the new owner and the old owner in the member list); a named player who is a member of another faction is refused (**oracle**, bob gives Reds to cat who owns Blues: ignored). **A named player who is in no faction need not be a member**: he can be made owner and the previous owner becomes a member (**source only**; not run). The old owner trying again after the change is ignored (**oracle**: he is no longer the owner). 253 to all; chat membership synced.
- **F6 Change tag (249).** The tag block must have a tag. Needs: faction exists; the tag is 1 to 4 characters; the faction has at least `FactionPlayersRequiredForTag` players counting the owner (members + 1); the tag is not used by another faction **unless the sender is the faction's owner**
  (the duplicate check is skipped for the owner's own connection, so an owner can take a tag another faction has: **oracle** `S-run`); the sender is the owner or has the capability. Effect: tag and colour stored, 253 to all. The colour int is stored and relayed as sent (alpha-blue-green-red order), except that a colour whose channels are all below 0.19 is raised: sending 0 (black) stored and relayed `0x00303030` (red, green, blue 48 each = 0.19, alpha 0); sending `0x7F4020C0` (green byte 0x20, below 0.19) was relayed in 253 unchanged, yet the meta-data save a late joiner received held red 0.7529, green 0.19, blue 0.251: the stored colour is clamped (alpha is not saved there) while the relayed int of that request still showed the unclamped value (**oracle** `S-run`, `tag black colour`, `tag with a colour`, `late_joiner_meta`; open question mp.people.014). Removing a tag (has tag 0) is refused (**oracle**).
- **F7 Change title (250).** Needs: faction exists, new title not empty; sender is owner or has the capability. **No length rule and no duplicate check** at rename: a one-character title and a title equal to another faction are accepted (**oracle**). The server relays 250 (old name, new title) to every fully connected client and sends no 253 for a rename (**oracle**: 4 of 4 clients got 250 and nothing else).
  The faction chat stays registered under the old name, so a later disband by the new name does not close the chat: members stay in a chat for a faction that no longer exists (**source only**: not run; open question mp.people.002).
- **F8 Disband (251).** Needs: faction exists; sender is the owner or has the capability. Effect: faction removed, 251 relayed to all fully connected clients, chat closed ([chat](chat.md) C1.6; see F7 for the rename case). Members are not told individually.
- **F9 Stats (254).** The player must be the sender's own. The server stores the two switches on the player and relays 254 to all other connections (not the sender). They are used by the PvP rules ([pvp](pvp.md) P4): "faction PvP" allows melee hits between members. "Show tag" decides whether the player's tag is shown. Not saved with the faction.
- **F10 Same faction** means one is the owner or a member of the same faction. Used for: friendly-fire rules, the player list and the world map showing members and same-safehouse players to each other.
- **F11 Chat.** The faction chat has all members and the owner; it is created and closed with the faction ([chat](chat.md)).

### Safehouses (S)

Options: `PlayerSafehouse` (false; players may claim), `AdminSafehouse` (false; only staff with the capability may claim), `SafehouseDaySurvivedToClaim` (0), `SafeHouseRemovalTime` (144 hours; 0 disables), `SafehouseAllowTrepass` (true), `SafehouseAllowFire` (true), `SafehouseAllowLoot` (true),
`SafehouseAllowRespawn` (false), `SafehouseAllowNonResidential` (false), `SafehouseDisableDisguises` (true), `DisableSafehouseWhenOwnerConnected` (false), `SafehousePreventsLootRespawn` (true), `MaxSafezoneSize` (20000), `SledgehammerOnlyInSafehouse`, `War*` (below).

- **S1 Claim (286).** Needs: the claiming player is the sender's own and online; the position square exists and lies in a building; no safehouse covers that square; the safehouse options allow it (`PlayerSafehouse` or `AdminSafehouse`); and the claim test passes. The claim test is: the player has no safehouse yet (when `PlayerSafehouse`);
  the player has survived `SafehouseDaySurvivedToClaim` days (unless staff); the building is not a spawn-region building (spawn buildings are refused); the player stands inside the building (not on an exterior square, within 2 tiles margin); no other character (player or zombie, animals excepted) stands within the building plus a margin of 2 tiles;
  the building is residential (every room named from a fixed list of residential names and at least one bedroom or living room) unless `SafehouseAllowNonResidential`; the area does not intersect another safehouse; the war claim state is free. A failed test drops the packet. **Oracle** `S-run`: a claim from outside the building was dropped; from inside, a building at x 10648, y 9366, width 11, height 15 gave the safehouse x 10646, y 9364, width 15, height 19 (title `Home1`, owner ann, 0 hit points), 288 to all four clients and 270 (type 5, tab 0) + 275 to the owner.
  Effect: a safehouse whose area is the building's bounding rectangle grown by 2 tiles on each side (x-2, y-2, width+4, height+4), owner the player, title as sent (empty titles keep the default `Safehouse`), 0 hit points, last visited now; 288 to all; safehouse chat created with the owner. Any war records on that safehouse id are removed.
- **S2 Claim by an administrator (287).** Needs the capability; (`PlayerSafehouse` or (`AdminSafehouse` and the capability)); title not empty; the named owner online; `width x height` not above `MaxSafezoneSize` (0 = no limit); no safehouse with the same corner id; no square of the rectangle already inside another safehouse. The rectangle is used as given (no margin).
  The administrator's own survival does not matter. Effect as S1 (288 to all, no chat is created for a safezone). The named owner may already have a safehouse (the "already member" test is skipped for staff). **Oracle** `S-run`: a plain user's 287 was a capability violation (`SafezoneClaim: no capability`, limit 1); the administrator's 287 with 10 x 10 made `ZoneB` for bob; 200 x 100 (exactly 20000) was accepted; 150 x 150 and 20001 x 1 were dropped; a rectangle overlapping `ZoneB` was dropped; a corner square that is not loaded is dropped ("square not found").
- **S3 Invite (279).** Needs: the safehouse exists; host and invited names not empty; the sender's connection owns the safehouse's owner (or has the capability); the invited player has no safehouse. The server remembers the invite and sends 279 to the invited player only (**oracle** `S-run`; an invite by a non-owner was a safehouse-family violation `owner not found`, counter 1/1; an unknown safehouse id was dropped before the checks).
- **S4 Accept or decline (280).** Needs: the safehouse exists; the invited player has no safehouse; the safehouse has an invite for that player. The invite is removed; an accept adds the player. The server sends 288 to all and relays 280 to all fully connected clients; on accept the safehouse chat is synced.
  (The sender must be the invited player, or staff: the "not member" family check.) **Oracle** `S-run`: bob's accept gave 288 (members [bob]) and 280 (accepted 1) to all four clients, and the chat join to bob; an accept without an invite produced nothing.
- **S5 Remove member (281).** Needs: the safehouse exists; the named player is not the owner; the sender owns the named player or the owner (the "member" family). Effect: member and respawn flag removed, 288 to all, chat synced (the member gets 271). **Oracle** `S-run`: removal by the administrator (who is not the owner but has the capability) removed bob, bob got 271 (chat 5, type 5); removing a name that is not a member or the owner is a family violation `player is not member or owner of safehouse`. If `SafehouseAllowTrepass` is false and the removed player is online and inside the safehouse area, the server teleports the player to the corner (x-1, y-1, 0) (223) and wakes him if asleep (96).
- **S6 Change owner (282).** Needs: safehouse exists; the named player is online, has survived enough, is not already the owner, and has no other safehouse; the sender is the owner (or staff). Effect: the old owner becomes a member, 288 to all, chat synced. The named player need not be a member (**oracle** `S-run`: ann made cat, a non-member, the owner; ann and bob became members; cat then handed it back to ann; a member's own request for himself was a family violation `owner not found`).
- **S7 Respawn flag (283).** Needs: the safehouse exists and the named player is a member or owner; the sender owns the named player or the safehouse's owner (the "member" family: members may set their own flag). Effect: the flag is stored; 288 to all (the respawn list). **Oracle** `S-run`: a member setting his own flag works (respawn [bob]); a member setting another member's flag is a violation (`player not found and sender is not owner`); a non-member is a violation (`player is not member or owner of safehouse`); flag 0 clears it. The flag is used only when `SafehouseAllowRespawn` is on (S11).
- **S8 Title (284).** Needs: the safehouse exists, title not empty, sender is the owner (or staff). 288 to all. No length limit or duplicate check; the title is the name used by the admin console commands. **Oracle** `S-run`: a member's request was a violation (`owner not found`), an empty title from the owner was dropped silently, the owner's request gave 288 with `Home2`.
- **S9 Release (285).** Needs: the safehouse exists; sender is the owner (or staff). Effect: safehouse removed, 285 relayed to all fully connected clients (clients remove it), the safehouse chat closed (the members get 271). **Oracle** `S-run`: a release by a member was a violation (`owner not found`); by the owner it gave 285 to all four clients and 271 to the two members. Releasing does not touch wars of the safehouse.
- **S10 Console and chat commands.** `/safehouse release` (113): releases the sender's own safehouse, answers as in [chat](chat.md) C9.2. Console and moderator commands: `addtosafehouse "<title>" "<player>"` (capability "set up safehouses"): the title is looked up by exact title; answers `Safehouse <title> not found`,
  `Player <name> is already a member of safehouse`, `Cannot find player with username <name>`, `Cannot find connection for player <name>`, or `Player <name> invited to safehouse <title>` (and sends 279 to the player with the staff member as host);
  `kickfromsafehouse "<title>" "<player>"` answers `Safehouse <title> not found`, `Player <name> not a member of safehouse <title>` or `Player <name> kicked from a safehouse <title>`; `releasesafehouse "<title>"` answers `Safehouse <title> not found` or `Safehouse <title> released` (and sends 285 to all). **Oracle** `S-run`: from the console `addtosafehouse "ZoneB" "ann"` answered `Player ann invited to safehouse ZoneB` and sent 279 to ann with the owner field `admin`; `kickfromsafehouse "ZoneB" "ann"` answered `Player ann not a member of safehouse ZoneB`; `releasesafehouse "ZoneB"` answered `Safehouse ZoneB released`.
- **S11 Effects of owning or entering a safehouse** (server rules; **source only** unless marked):
  - Trespass: when `SafehouseAllowTrepass` is false, a player who is not a member, not staff with the "go inside safehouses" capability, and not in an active war against it, is moved out. About every 20 seconds per player (a checker running per player) the server teleports a player found inside a safehouse area to (x-1, y-1, 0) of the safehouse and wakes him if asleep (packet 223: player online id, x, y, z f32). **Oracle** `S-run`, `trespass_40s`: bob stood inside a safehouse of x 10646, y 9364 and received 223 to (10645.0, 9363.0, 0.0) at 13.7 s and again at 33.7 s after being placed (his bot kept reporting the old position). The same check runs for all players when the owner disconnects. The client also refuses to climb into a safehouse building. `DisableSafehouseWhenOwnerConnected` suspends the protection whenever one safehouse member is online (the connected count is refreshed every 3,000 updates on a client).
  - Membership refreshes the "last visited" time of the safehouse at the same check when a member or the owner is inside; `SafeHouseRemovalTime` hours after the last visit the server removes the safehouse and sends 285 to all (checked once a second).
  - Loot: with `SafehouseAllowLoot` false, a player who is not a member (and not in an active war, not staff) cannot move items to or from containers inside the safehouse (an item transaction is refused).
  - Fire: with `SafehouseAllowFire` false, fire does not start or spread on safehouse squares on the server; `NoFire` also stops walls burning.
  - Respawn: with `SafehouseAllowRespawn` and the player's respawn flag, a new character is placed at the safehouse (x + height / 2, y + width / 2, floor 0: the half-height is added to x and the half-width to y), overriding other spawn choices (the character-creation spec). This is a quirk (axes swapped); open question mp.people.004.
  - `SafehouseDisableDisguises`: disguise name hiding is not applied inside safehouses. `SafehousePreventsLootRespawn`: loot respawn skips safehouse squares. `SledgehammerOnlyInSafehouse` / `AllowDestructionBySledgehammer`: destruction rules for the sledgehammer packet (objects spec).
  - The safehouse area is highlighted to staff in debug mode only.
- **S12 Hit points.** A safehouse has hit points (0 at creation). The war timer adds one when a claim is not answered or is refused; when the count reaches `WarSafehouseHitPoints` (default 3; 0 never) the safehouse is removed (285 to all) instead of syncing.

### War (W)

Options: `War` (false), `WarStartDelay` (600 s, min 60), `WarDuration` (3,600 s, min 60), `WarSafehouseHitPoints` (3).

- **W1 Checks on 267.** With `War` off every request is dropped. The safehouse must exist. The state must be a legal successor of the record's current state: Claimed (4): the attacker must be one of the sender's players (no record needed; a second claim by the same attacker is accepted); Canceled (6): needs a record in state Claimed and the attacker is the sender's player;
  Accepted (5) or Refused (3): needs a record in state Claimed and the sender must be the safehouse owner; Started (1) needs a record in state Accepted; Blocked (2) needs a record in state Canceled; Ended (0) needs a record, or the capability "go inside safehouses". (**source only** for the legal-successor table; **oracle** `S-run`: a claim for another attacker's name and an acceptance by a non-owner were dropped; an acceptance by the owner and a claim by the attacker's own connection were accepted.)
- **W2 Timeline.** A claim for a (safehouse, attacker) pair that has no record creates one with state Claimed and the deadline `now + WarStartDelay`; the 268 that follows carries the deadline as server clock milliseconds (**oracle** `S-run`: 104814693 for a claim made with `WarStartDelay` 60). **A request on an existing record changes the state only and keeps the deadline**: the owner's Accepted (5), a repeated Claimed (4), Refused (3) and Canceled (6) all went out with the unchanged deadline.
  At each server update a record whose deadline has passed moves on: Claimed (unanswered) or Refused: the safehouse gets one hit point (S12) and the record becomes Ended and is removed; Accepted: the deadline becomes now + `WarDuration` and the state Started; Started: Ended and removed; Canceled (by the attacker): the deadline becomes now + `WarDuration` and the state Blocked (the attacker cannot claim again while any record of his exists); Blocked: Ended and removed.
  Because the state at the deadline is the last one requested, a claim followed by a refusal and then a cancellation ends as Canceled. Every state change is sent as 268 to all clients. **Oracle** `S-run`: accepted war: 268 state 1 (Started) arrived 53 s after the accept, i.e. at the claim's deadline, with the new deadline 60 s later (104874736); a canceled claim became state 2 (Blocked) at its deadline with a deadline 60 s later (104934834) and state 0 (Ended) at that deadline;
  an unanswered claim by bob (`WarStartDelay` 60): 268 state 4 (deadline 104981710), then after 60.0 s a safehouse sync with hit points 1 and 268 state 0 with the same deadline; the safehouse then had 1 hit point (`WarSafehouseHitPoints` 2).
- **W3 Effect of an active war** (state Started): the attacker, the attacker's faction and the defenders count as "relevant"; relevant players can enter and use the safehouse regardless of membership (trespass, loot, interaction rules of S11). A defender is the owner, the owner's faction and the safehouse members.
- **W4 Switching `War` off** ends and removes every record at the next update (268 with state Ended each). A new safehouse removes any record for its id. A client creating a claim is refused locally when it already has a claim record or is a member (client rule).
- **W5 New clients** get one 268 per record at login (**source only**).

### Trading (T)

- **T1 Request (261).** The sender's player must be the sender's own and the other player online; nothing else is checked: **no distance, no line of sight, no check that the players are not the same player**. The server records "sender asked other" and forwards 261 to the other player (**oracle**). Requesting yourself is forwarded to yourself, and a request between players 36 tiles apart is forwarded (**oracle** `S-run`).
- **T2 Accept (262)** from the second player: only when a request from the first player to the second exists (and then it is consumed): the server opens a trade between the two and forwards 262 to the first player. Otherwise ignored (**oracle**: an accept without a request, and an accept after a reject, were ignored).
- **T3 Reject (263):** consumes the request and forwards 263 to the requester. Otherwise ignored.
- **T4 Offer (264 / 265).** Only inside an open trade (otherwise ignored). 264: the item id must be in the sender's inventory (otherwise dropped as inconsistent); the item is added to the sender's offer, **both seals are cleared**, and the other player gets 264 with the saved item. 265: removes the item id from the sender's offer, clears both seals, forwards 265.
  An item can be offered twice; the server does not forbid offering equipped or container items (**source only**). **Oracle** `S-run`: the item of the other player was refused, an offer before the accept was ignored, a remove was relayed with the item id.
- **T5 State (266).** Only inside an open trade (a "window closed" from a player who has no trade still consumes a pending request). 1 sealed / 2 unsealed set the sender's seal and are forwarded; 0 closed cancels the trade and is forwarded; 3 finalize succeeds only when both seals are set, queues the trade and is forwarded to the other player; with a missing seal it is ignored and not forwarded.
- **T6 Exchange.** For a finalized trade the server, at its next update: removes the sender's offered items from his inventory and sends the owner a "remove items from container" (126), likewise for the other, then adds each side's offered items to the other's inventory and sends "add items" (125) to each, then saves both characters. The items are not re-checked at this moment: an item that was moved away since being offered is simply not removed but is still added to the other player; if either player is no longer fully connected the exchange is skipped for both.
  (**oracle** `S-run`: after both seals and the finalize, ann got 126 then 125 for her inventory container (type 7, player 0) and bob the same for player 4, bob received the finalize relay (266 state 3); inventory counts: ann axe 0 hammer 1, bob axe 1 hammer 0.)
- **T7 Cancellation.** A player's death, disconnect or the end of the session cancels his trade: both players get 266 with state 0 from the server. Open requests of a player are dropped when he leaves.

### Medical check (M)

- **M1 Request (35)** from A to B is dropped when B is more than 2 tiles away in x or in y, or 1 level or more away in height (checked on the server positions); otherwise recorded and forwarded to B. **Accept (36)** from B (sender field B, other A) is dropped when the same distance test fails or when A has no pending request to B; otherwise the request is consumed and 36 forwarded to A.
  **Reject (37)** consumes the request without any message to A. **Oracle** `S-run`: a request at 2 tiles was forwarded to B; B's accept was relayed to A with the sender field set to B's online id; a second accept without a request, and a reject, produced nothing for A.
- **M2 Body damage stream (24).** The viewer (A) sends type 0 (start) naming the viewed player (B): the server remembers (viewed, viewer). Every 0.5 s while it exists the server compares B's body-damage with what it last sent to A and, when something changed, sends type 2 to A:
  the byte 50 and overall health f32, pain level u8, fake-infection u8, infection f32 (when overall health changed by a whole number, the pain level, the fake infection or the infection changed); then per changed body part: 64, part index u8, then per changed field: field id u8 (1 to 41, table in [pvp](pvp.md) P9) and its value (bool u8 / f32 / string), then 65; the stream ends with 65. Type 1 (stop) removes the stream. The stream has no request check: any player can watch any other online player (**source only** for the absence of checks). **Oracle** `S-run`, `body_damage_stream`: the first update (159 bytes, 0.06 s after the start request) was seventeen part blocks `40 <part> 18 0000 23 0000 41` (bandage type and splint item as empty strings, because the viewer's copy starts with no strings), the second update came 2.2 s later after a scratch was set on part 0: `32 <overall f32> <pain u8> <fake u8> <infection f32>`, `40 00 01 <health f32> 07 01 0d <scratch time f32> 18 0000 41`, `41`.

## Ranges and edge cases

- A faction or safehouse name containing non-ASCII characters is stored as sent; lengths count UTF-16 units. Names are case sensitive everywhere.
- A request naming a faction that was renamed under the sender's feet (old name) finds nothing and is dropped.
- A player can be owner of one faction and one safehouse at the same time; a player cannot be in two factions or two safehouses (invite, accept, create and owner changes all test it, with the exceptions named above for creation by staff and cheats).
- An invite stays valid until accepted or declined, across the invited player's reconnects, and is lost on server restart.
- Maximum list sizes: member count is sent as i16 (32,767).

## Randomness

Tag colour of a new faction: each of red, green, blue uniform in 0.3 to 1.0 (source). Nothing else is random.

## Lua-visible API

Engine functions the shipped Lua calls (class D): `sendFactionCreate(title, username)`, `sendFactionInvite(faction, host, invited)`, `acceptFactionInvite(faction, host, invited, accepted)`, `sendFactionRemoveMember(faction, username)`, `sendFactionChangeOwner(faction, username)`,
`sendFactionChangeTag(faction)` (reads the tag and colour from the Lua object after `faction:setTag(text)` / `faction:setTagColor(color)`), `sendFactionChangeTitle(faction, title)`, `sendFactionDisband(faction)`, `sendFactionStatsChange(player)`; `sendSafehouseClaim(square, player, title)`, `sendSafezoneClaim(username, x, y, h, w, title)`,
`sendSafehouseInvite(safehouse, host, invited)`, `acceptSafehouseInvite(safehouse, host, invited, accepted)`, `sendSafehouseChangeMember(safehouse, username)`, `sendSafehouseChangeOwner(safehouse, username)`, `sendSafehouseChangeRespawn(safehouse, username, flag)`, `sendSafehouseChangeTitle(safehouse, title)`, `sendSafehouseRelease(safehouse)`,
`requestTrading(you, other)`, `acceptTrading(you, other, accept)`, `tradingUISendAddItem(you, other, item)`, `tradingUISendRemoveItem(you, other, item)`, `tradingUISendUpdateState(you, other, state)`, `requestMedicalCheck(target, requester)`, `acceptMedicalCheck(target, requester)`, `rejectMedicalCheck(target, requester)`,
`sendWarManagerUpdate(safehouseId, attacker, state)`.
Classes: `Faction` (static `getFactions()`, `getFaction(name)`, `getPlayerFaction(player or name)`, `isAlreadyInFaction(player or name)`, `factionExist(name)`, `tagExist(tag)`, `canCreateFaction(player)`, `isInSameFaction(player, other)`; instance `getName()`, `setName`, `getOwner()`, `isOwner(name)`, `isMember(name)`, `getPlayers()`, `getTag()`, `setTag`, `getTagColor()`, `setTagColor(ColorInfo)`, `canCreateTag()`, `addPlayer`, `removePlayer`),
`SafeHouse` (static `getSafehouseList()`, `getSafeHouse(squareOrTitle)`, `hasSafehouse(player or name)`, `isSafeHouse(square, username, disable)`, `isSafehouseAllowLoot(square, player)`, `isSafehouseAllowInteract(square, player)`, `isSafehouseAllowTrepass(square, player)`, `getSafehouseOverlapping(x1, y1, x2, y2)`, `canBeSafehouse(square, player)` (returns the reason text, empty when allowed),
`addSafeHouse(x, y, w, h, username)`, `removeSafeHouse(safehouse)`; instance `getTitle()`, `getOwner()`, `isOwner(player)`, `getPlayers()`, `getPlayersRespawn()`, `isRespawnInSafehouse(name)`, `getX()`, `getY()`, `getW()`, `getH()`, `getHitPoints()`, `getOnlineID()`, `containsLocation(x, y)`, `playerAllowed(player or name)`), `WarManager` (`getWarRelevent(player)`, `getWar(id, attacker)`, `isWarClaimed(id or name)`, `isWarStarted(id, name)`, states `Ended` .. `Canceled`).
Events: `ReceiveFactionInvite(faction, host, invited)`, `AcceptedFactionInvite(factionName, host)`, `SyncFaction(name)`, `ReceiveSafehouseInvite(safehouse, owner, invited)`, `AcceptedSafehouseInvite(title, owner)`, `OnSafehousesChanged`, `OnWarUpdate`, `RequestTrade(a, b)`, `AcceptedTrade(a, b, accepted)`, `TradingUIAddItem`, `TradingUIRemoveItem`, `TradingUIUpdateState`, `RequestMedicalCheck`, `AcceptedMedicalCheck`.

## Harness

`python3 tools/oracle/mp_people_social.py` (run `S-run`). Checker of the golden events: `python3 tests/oracle/multiplayer/people/check_people.py` (34 expectations over the three specs). Codecs: `tools/protocol/mp_codecs/people.py`. Meta-data decoder: `decode_meta` in the same tool.

## Not specified (open)

Designation zones (the fourth list in 110) are in the objects/world spec. The saved item inside 264 s2c is the item save format. The loot respawn and sledgehammer rules that reference safehouses are in their own specs. Persistence file layout: replication spec.
