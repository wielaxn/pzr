# What the server checks in client packets (anti-cheat), item transactions, chat and vehicle entry

Ledger ids: net.check.policy.001, net.check.speed.001, net.check.hit.001, net.check.capability.001, net.check.items.001, net.check.chat.001, net.check.vehicle.001
Tier: exact (rules), statistical (none)
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/protocol/anti-cheat.md"

## Behaviour

The dedicated server of this build validates many client packets before it acts on them. The checks and the action they take are set by ten server options.
This spec states, per check, what is compared, the limits, what happens to the packet and to the sender, as measured with protocol bots
(`tests/oracle/ownership/net_run.py`, runs listed in [simulation-ownership](simulation-ownership.md) "Runs") against the stock server with its default options. It **corrects
Q077** (the earlier statement that the server accepts any position): the first update after a jump is applied, but the sender is counted and kicked when it repeats (S1 to S3).
Packet layouts: [packets-second-set](packets-second-set.md). Hosted (listen) games: K8.

## Rules

### K. The policy

- **K1 Ten options choose the action per check family.** Values: 1 ban, 2 kick, 3 log only, 4 disabled. Defaults, read from the running server and from the login option list
  (137 options, the same values in both): AntiCheatSafety 2, AntiCheatSpeed 2, AntiCheatNoClip 4 (disabled), AntiCheatHit 2, AntiCheatPacketException 4 (disabled), AntiCheatPermission 2,
  AntiCheatXP 2, AntiCheatSafeHouse 2, AntiCheatPlayer 2, AntiCheatChecksum 2; SpeedLimit 70.0 (the vehicle speed limit, S5). (run 20261105T003621Z-12cd2f `server_options`.)
- **K2 Each check has a counter per connection and a limit.** The server logs `Anti-cheat="<check>" ... counter=n/limit action="Kick"` on every violation (a warning line in the server's console log). Limits seen in
  those lines: Speed 4, HitWeapon 2, HitShortDistance 2, HitLongDistance 2, Target 2, VehicleEnter 2, Capability 1. Safety, PlayerUpdate, NoClip and the safehouse checks: limits **source only** (Safety 1, PlayerUpdate 4, NoClip 4, safehouse 1).
- **K3 At the limit the action runs.** With value 2 the sender receives a kicked packet (115: description `UI_Policy_Kick`, reason `UI_ValidationFailed`) and the connection is closed: seen after the 4th speed violation (run
  20261105T002645Z-88f249), the 2nd hit-distance violation (20261105T002752Z-365331) and the 1st capability violation (K6, 20261105T004445Z-45f62c). Value 1 bans the user name first (**source only**); value 3 only logs (**source only**).
- **K4 A server started in debug mode never kicks or bans.** The same lines are logged and the counters keep rising past the limit (counter=8/2 seen), and the packets are still rejected. (Debug server: runs 20261105T002310Z-50b029 and 20261105T003212Z-33effb.)
  Every measurement below that could end in a kick was made on such a run, and the kick itself on a normal run.
- **K5 Counters fall by one every 150 s** for each check (a `cooldown` line lowered 8/2 to 7/2 in a 170 s run). Roles with the capability "cannot be kicked by anti-cheat" are exempt (**source only**).
- **K6 A packet type whose required capability the role lacks counts as a violation of the "Capability" check (limit 1) and kicks at once.** A plain player sending teleport (223) was kicked on the first packet
  (`Teleport: no capability counter=1/1`) and its position did not change. Most types need only the capability to be logged in; the source lists other capabilities for teleport (223), sandbox options (107), player experience from a client (172) and remove items (126) (**source only** except teleport).
- **K7 A packet that fails its consistency test is dropped silently, without counting.** Consistency means: the player named is one of the sender's own players, the item id is in that player's inventory, the target exists, and for a zombie hit report the sender owns the zombie.
  Measured: a hit with another player's weapon id (zombie unhurt, no log line), with an id that exists nowhere (same), a bite report from a client that does not own the zombie (no damage, no kick), a transaction naming the sender's player slot 1 (no reply at all).
- **K8 Hosted games.** The checks are on only when the server is not a hosted (cooperative) one, or when the host's client sets its own anti-cheat flag (**source only**; not measured: a hosted game is started by the stock client, which was not available).

### S. Position updates (13, 14) and speed

- **S1 The server measures speed itself; the reported speed field is not used.** It keeps a sample (position, time) per player and takes a new one when at least 1 s has passed since the last; the speed of a sample is the distance to the previous sample divided by the elapsed time.
  A player update is rejected, and counted, when the speed of the latest sample is above 20.0 tiles per second (the limit shows as `limit=20.000000`); no check is made until a first sample exists (the first 15 s after the connection: **source only**).
- **S2 The update that carries a jump is applied, because it is checked against the previous sample.** The next updates are rejected until the next sample clears the speed. A bot that stood still after jumping 15 tiles was never counted; after a 60-tile jump 3 violations were logged (speed 46.80, three
  updates 0.4 s apart) and the server position equalled the client's from the first update on (difference 0.0 at every 0.5 s sample); after a 150-tile jump the speed was 123.97 and the fourth violation (counter 4/4) kicked the bot. (run 20261105T002645Z-88f249.) A jump of 300 tiles twice in a row gave speeds of 242.1 and 242.9.
- **S3 Walking at up to 12 tiles per second was never counted** (seven walks of a bot at 12 tiles per second, 10 to 120 tiles from its start: no log line; run 20261105T003910Z-28027d). **Q077 is therefore corrected**: the earlier ownership run `player` saw "any value accepted" on a debug server (K4).
- **S4 Not measured:** the walls check (NoClip, disabled by default), the player-update timeout (no update for 30 s counts as a violation of the Player check: **source only**), and the permission check on the animation-variable bits sent in the player update (god mode and invisible; **source only**).
- **S5 Vehicles:** the limit for a player driving is SpeedLimit (70.0 by default) tiles per second: **source only**.

### H. Hit reports (152 and its report types, 159)

The checks run in this order for each report; the first that fails stops it.

- **H1 Long distance (counter limit 2).** The attacker's real position (server value) to the target farther than 76.8 tiles: rejected. 76.8 = 8 x 8 x 1.2 where 8 is the connection's relevant range in chunks (measured: `distance=103.000000 > range=76.800003`). Applies to player, animal, square and object reports.
- **H2 Weapon range (limit 2), melee and ranged.** Rejected when distance minus 5.0 is greater than the weapon's maximum range. Measured with a baseball bat (range 1.25): accepted at 1.79 and 4.35 tiles, rejected at 6.46, 7.03, 8.30, 9.65, 13.99, 29.98 (`distance=6.458241 is greater than weapon range`); with a pistol (range 15.0) accepted at 4 tiles.
  The same check rejected hits on a player at 33 and 63 tiles (`distance=33.000000`). The 5.0 is read from the source and fits the measured boundary (between 4.35 and 6.46); the exact boundary was not scanned.
- **H3 Ammunition (limit 2).** An aimed firearm with no round loaded and none chambered is rejected (`not enough ammo`); with 6 rounds the hit was accepted and the server's count dropped to 5 (so the server, not the client, spends ammunition).
- **H4 Attack rate (limit 2):** "attack rate is too high". Two single-hit reports 0.1, 0.3, 0.5 and 1.0 s apart were all accepted: the threshold was **not found**; the source gives 400 ms for melee, 150 ms for single-shot and 15 ms for automatic weapons (class E, unconfirmed).
- **H5 Short distance (limit 2), zombie bites.** Zombie to victim farther than 10.0 tiles: rejected (`distance=16.501448 > range=10`); the same rule covers zombie hits on structures and vehicle hits.
- **H6 Target (limit 2), zombie bites.** The victim must be one of the sender's own players: a bite on another player 4 tiles away from the zombie was rejected (the server log line `invalid target counter=1/2` for the bite packet, health unchanged, run 20261105T004528Z-ceb7a8). A bite on the other player from 16.5 tiles was stopped by H5 first.
- **H7 Safety and player-versus-player (limit 1):** a hit on a player is rejected when the victim is in god mode, when the server option PVP is off, when both players have their safety switched on and the safety system is on, or when attacker or victim stands in a non-PvP zone, or for faction members with ranged weapons: **source only** (the runs switched safety off first; PVP true and SafetySystem true are the defaults).
- **H8 What a rejected report does:** the attacker's own copy is played as a plain attack, the other clients near it receive the empty report (7 bytes), and nothing changes in the world. See [packets-second-set](packets-second-set.md) C3.

### T. Item transactions (120)

- **T1 The server answers a request at once with "accept" and the duration, then does the move itself when the duration is over and sends "done".** Durations measured: drop on the floor 300 ms; pick up from the floor 1,000 ms; a plank into a duffel bag 2,880 ms; the plank back 7,200 ms (the duration depends on the item and the containers; the formula was not derived).
  (run 20261105T003037Z-99ad47.)
- **T2 A request is rejected (state 0, 2 bytes) when:** the item id is not in the stated source container (987654), the item is in another player's inventory, or a bag is moved into itself. No log line and no counter.
- **T3 No distance rule for ordinary containers.** A plank lying 30 tiles away was picked up (accepted and done in 1.08 s) and an item was dropped "on a floor square 30 tiles away": the server dropped it next to the player instead (the floor destination is resolved to the player's own square or a free neighbour).
  Only vehicle containers have a distance rule (5.0 tiles: **source only**) and safehouse containers refuse non-members (**source only**).
- **T4 Server-side limits (source only):** a destination refuses an item it does not allow, a container beyond its capacity refuses more weight, and an item already in an open transaction cannot be moved by a second one.
- **T5 Others see drops and pick-ups as map-item packets:** the second bot received one 129 (add item to map) for the drop and one 132 (remove item from square) for the pick-up, nothing for the bag moves.
- **T6 Equip (19):** the server takes the two item ids, looks them up in the sender's inventory and sets the hands; an id it does not find (another player's axe, an unknown id) leaves that hand empty. It relays the result to the others. No counter. (run 20261105T004403Z-dbba15.)
- **T7 Loot generation:** a container nobody has opened is filled by the server when a client sends 134, and the content goes to all clients near it in 125 (cap12: 1 request, 215 content packets): **source only** for the trigger; the packets are in cap12.

### C. Chat (272, 273, 113)

- **C1 The server forwards a chat line to every member of the chat except the sender.** The sender's own connection receives nothing back (no packet came back to the sender in any chat run). A line is dropped silently when the chat id is unknown, when the sender is not a member, when the author name is not one of the sender's players (forged author), or when the chat is the server chat (clients may not write in it).
- **C2 Range chats deliver by distance from the speaker.** Say: 30 tiles (delivered at 29.2, not at 44.0); shout: 60 tiles (delivered at 59.1, not at 79.1); general chat has no range (delivered at 119 tiles). The ranges come to the client in the join packet (270), say 30.0 and shout 60.0 (`range`).
- **C3 Slash commands (113):** the server answers to the sender in the server chat. `/roll 6` and `/card` produced "botA rolls a 6-sided dice and obtains 5" and "botA drew the King of Diamonds" (the server sends these two answers to every member of the server chat: **source only**, the second bot had been kicked by then); an unknown command gives "Unknown command <name>";
  a command that needs a capability the plain role lacks (players, additem, servermsg) gives `Player "<name>" has not right to execute "<command>" command` and nothing else, with no counter.
- **C4 Whisper chats:** 274 with the sender's and a connected player's names creates a chat that both receive in a join packet (270, type 1, with the two names) and a tab (275); a message in it reaches the other player. A missing name gives 278 (player not found). (run 20261105T003910Z-28027d.)
- **C5 Server chat options in the login list:** ChatStreams "s,r,a,w,y,sh,f,all", GlobalChat true, ChatMessageCharacterLimit 200, ChatMessageSlowModeTime 3: effects on the server **not measured**.

### V. Vehicles

- **V1 Entering needs the player within 7.0 tiles of the seat's outside position (or its door).** Accepted at 1.0 and 3.5 tiles from the car's centre, rejected at distances of 9.16 and 37.14 (the server log line `distance=9.162110 > max=7.000000` for the enter packet, counter 1/2 and 2/2). A rejected enter is answered with an exit packet to the sender (**source only**).
  An accepted enter set the vehicle's driver (seat 0) to the bot and the server relayed 81 to the other bot (run 20261105T003212Z-33effb).
- **V2 Exit:** accepted without checks; the driver is cleared and 82 is relayed.
- **V3 Who simulates a vehicle:** when seat 0 is taken and the engine is running the server hands the vehicle's authority to the driver's client (it sends physics, 71 and 72); with the engine off the vehicle stays under the server; when the driver leaves it returns to the server (**source only**; the bot cannot drive).

## Quirks and fixes

Q077 (corrected in this file): the server does check player speed. The remaining facts in the registry row: the first update after a jump is applied, and no correction is sent to the cheater. Q088 (candidate): a kick after four rejected updates because a single jump of 60 to 150 tiles
makes several consecutive updates violate the limit (several counts for one act); not a bug to fix.

## Ranges and edge cases

A bot that moves 20 to 70 tiles at once gets 1 to 3 counts and no kick; two such jumps within 150 s kick. A new connection starts with all counters at 0.

## Randomness

None.

## Lua-visible API

`getServerOptions():getOption("AntiCheatSpeed")` and the other nine option names (return the value as text), `getOnlinePlayers()`.

## Harness

`tests/oracle/ownership/net_run.py` phases `antihit`, `speed`, `bite2`, `target`, `capability`, `items`, `vehicle`, `equip`, `chat`, `chat2`, `passive`; the server's console log of each run is in
`.local/golden/ownership/<run id>/server.log` (grep `Anti-cheat`).
