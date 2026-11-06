# Who simulates what in a server game

Ledger ids: net.own.zombies.001, net.own.player.001, net.own.health.001, net.own.items.001, net.own.vehicles.001, net.own.damage.001          Tier: exact (rules), statistical (timing, wound types)
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/protocol/simulation-ownership.md"

## Behaviour

In a multiplayer game the dedicated server does not run every part of the world. For zombies and for the player's own
position, a connected client is the simulator and the server mostly stores and relays what the client reports. For body
health and the world's items the server holds the state and pushes it. This spec says, per behaviour, who owns it, what
the owner sends, and what the server accepts, as measured with protocol bots (`tools/protocol/bot.py`) that behave like
a client but simulate nothing, against the stock server, with an oracle mod reading the server's own state
(`tests/oracle/ownership/`). Packet numbers refer to `spec/protocol/packet-ids.tsv`.

## Rules

### Z. Zombies

- **Z1 Each zombie has at most one owner: a connected player.** The server's view of a zombie holds the owner (a
  player) or none. Zombies the mod placed within reach of a bot were owned by that bot within 1.2 s; zombies far from every
  player had no owner. Measured: 28 zombies around one bot, 10 owned (distances 7.5 to 27.9 tiles) and 18 unowned (distances 56.7 to 115.5, the
  server's own population). (run 20261104T065621Z-f4eb35 phase zombies; world.jsonl.) Zombies placed at 24 to 47 tiles in
  the range runs were owned too (20261104T065811Z-e32881 `range_result`, 20261104T070153Z-e6cb7f `range2_result`).
- **Z2 An owned zombie is simulated by its owner, never by the server.** A bot that sends no zombie updates left every owned
  zombie exactly where it was put: over 60 s, 28 zombies, largest displacement 0.000 tiles; the same for zombies without an
  owner. Eight zombies standing 8 tiles from a standing bot never moved or attacked. So server-side zombie movement does not
  exist: movement, targeting and attacks happen in the owner's client, and the server stores the positions the owner reports
  (zombie simulation, packet 46 client to server) and sends them to the other clients that can see the zombie (zombie
  synchronisation, packets 48 unreliable and 49 reliable, server to client).
- **Z3 Owner choice by distance, box-shaped range.** A zombie has an owner only when it is inside a square around some
  player: owned at an offset of (46.6, -9.2) and at (-39.8, -40.1) from the player (Euclidean distance 56), not owned at
  (48.3, -6.0), (49.1, -2.9), (50.9, 3.1). So the cutoff is between 46.6 and 48.3 tiles on an axis (6 chunks of 8 tiles =
  48 is the likely value, source: the range minus 2 chunks) and it is a square, not a circle. The bots used the view range 13.
- **Z4 Hand-over with hysteresis.** A zombie keeps its owner until another player is more than 1.618 times closer; then the
  closer one takes it, and a zombie with no owner goes to the first-connected player in range unless a later one is more than
  1.618 times closer. Measured with two bots 59.5 tiles apart (run 20261104T065811Z-e32881 `two_result`): zombies placed while
  only the first bot existed and left to the second bot's walk-in stayed with the second where it had been more than 1.618
  times closer when it passed (the zombie at distances 27.5 / 35.4 belongs to the second bot although the first is nearer);
  zombies placed with both bots present: distances (first / second) 8.3 / 52.0, 19.9 / 39.9 and 24.2 / 42.1 went to the first;
  39.8 / 20.1, 51.9 / 8.5 and 34.4 / 25.2 to the second (history); 30.6 / 29.2 went to the first. A new owner is set within about
  1.2 s of the condition. Source only: ownership is re-evaluated at most once per 2 s per zombie; a zombie that targets or is
  grappled by a player goes to that player when within range; an option can rotate zombies round the players each update; a
  zombie near a fast-driven vehicle goes to the driver; a dead zombie keeps its owner until it lies on the ground.
- **Z5 What the owner is told.** The server sends each connected client a zombie list (packet 45, server to client) with the
  ids it owns, about every 2.2 s (27 lists in 60 s; also sent to a bot that owns none) and the synchronisation packets for
  zombies it can see; the individual zombie control packet (55) was not sent in these runs and appears only in the stock-client
  capture (`spec/protocol/packets-first-set.md` P1.7).
- **Z6 Spawning and removal belong to the server.** Zombies are created by the server's population manager (or a command,
  or a mod) and announced to clients by the lists and synchronisation packets; a server-side removal
  (`removeFromWorld`, `removeFromSquare`) and a server-side kill (health 0 and `Kill`) sent no deletion (50), stagger (52),
  death (53) or fall (57) packet to the bot that owned the zombie in these runs; the zombie list shrank/grew with the next list.
  What a real owner reports on a kill (53 client to server) is source only (the bot owns no simulation).
- **Z7 Unowned zombies are frozen.** Zombies with no owner (nobody within range) do not move in the server; the world
  outside every player's range is not simulated (the population manager keeps those as virtual zombies; not measured here).

### P. The player's position

- **P1 The client owns its player's position, within a speed check.** The server takes the position a client reports and applies it, and does not send a correction;
  it measures the speed itself (not the speed the client reports) and counts and, at the limit, kicks a player that moves faster than 20 tiles per second: details, counts and the kick in
  [anti-cheat](anti-cheat.md) S1 to S3. **This corrects the first version of this rule** ("any value, 400 tiles accepted, no check"), which was measured on a debug-mode server where the checks only log (K4).
  Measured on a normal server: a 15-tile jump was never counted, a 60-tile jump was counted 3 times and applied from the first update, a 150-tile jump was counted 4 times and kicked the bot (run 20261105T002645Z-88f249); a bot walking at 8 tiles per second
  for 10 s (the first measurement, 80 tiles) and at 12 tiles per second (run 20261105T003910Z-28027d) was never counted. (quirk Q077, corrected)
- **P2 The server relays the position** to other clients that can see the player (player update, packets 13/14): two bots saw
  104 player updates each in the same 40 s.

### H. Health and stats

- **H1 The server owns body health, hunger, thirst and the rest and pushes them.** Body-part health (169, every 0.5 s),
  player damage (167, every 2 s), stats (168, every 1 s) and movement injuries (170, every 2 s) are sent by the server; a
  change made in the server (30 damage added to a hand, the body's overall health from 100 to 97.0) reached the client in the
  next body-health packet: the first hand reading changed from 100.0 to 70.65 within the next 0.5 s, then recovered slowly
  (70.65, 70.70, 70.74, 70.79) as the server's healing ran. The client's own player update contains no health, and the
  server's value was not overridden by the bot's later updates.
- **H2 What the client reports** about hits it takes or deals is covered by section D below. Packet 24 (body damage update) is not a hit report: the client's form only starts and stops the server's stream of
  another player's body damage to it (type start, stop; **source only**); the update itself goes from server to client.

### D. Damage (the patch notes say damage calculation moved to the server in this build)

Measured with protocol bots that send hit reports (152 and 159, [packets-second-set](packets-second-set.md) C1 to C4) for items and zombies the stock server's Lua mod placed, and a mod that read the server's zombie and player health. The result: the notes are right for
player against player and for the wounds from zombie bites; damage to zombies is still a number the attacker's client reports, within limits.

- **D1 Player hits zombie: the attacker's client reports the damage and the server applies it.** Zombie health starts at 1.0. A melee report with claimed damage 0.1, 0.5, 1.0, 2.0, 5.0 left the zombie with health 0.985, 0.925, 0.85, 0.70, 0.25: a loss of **0.15 per point of claimed damage**
  (claim 0.0 changed nothing); claims of 50 and 200 killed it within 1.6 s (it left the zombie list). The 0.15 is the melee damage reduction factor of the game's combat settings. (run 20261105T001518Z-882038.)
- **D2 A claim outside 0 to 200 is ignored.** Claims of 250 and -5 were replaced by the server's own roll for the weapon (0.6948 and 0.6718 in two draws, losses 0.1042 and 0.1008 = 0.15 x damage), and the other clients were sent that number. The range limits 0 and 200 are from the source (class E) and consistent with the three
  accepted values 50, 200 and 0; the boundary was not scanned.
- **D3 Firearms are not reduced.** A pistol report claiming 0.3 left the zombie with 0.70 (twice): no 0.15 factor for ranged weapons. The server spends the ammunition (6 rounds became 5) and rejects a report with none left ([anti-cheat](anti-cheat.md) H3). (run 20261105T002310Z-50b029.)
- **D4 Player hits player: the client's damage and the hit roll are ignored; the server decides.** 14 reports with claimed damage 0 (2), 50 (2), 200 (2) and 1 (8) all landed (14 of 14 hits at melee range) and the victim's overall health fell by 28.2 on average (10.0 to 40.0), with no relation to the claim
  (claim 0.0 lost 30.0 twice; claim 200 lost 20.0 twice). The damage number the server relayed to the other client was its own (0.011 to 0.259, mean 0.12). Each hit left one body part at health 0 with a scratch or a cut. (run 20261105T001818Z-a69f68.) The hit chance used for a player target is the server's roll (**source only** for the formula; every one of 14 hits landed, so the chance at that range is near certain).
  Hit against a player needs safety switched off for the pair and PVP on ([anti-cheat](anti-cheat.md) H7); the runs switched safety off.
- **D5 Zombie bites player: the zombie's owner reports, the server decides the wound.** The owner's client sends the zombie, the victim and the body part (159). The server (a) drops the report unless the sender owns the zombie, the victim is one of the sender's own players and the zombie is within 10 tiles of the victim ([anti-cheat](anti-cheat.md) K7, H5, H6),
  (b) wounds the **reported body part** (72 of 72 reports wounded the named part, parts 3, 6 and 8), and (c) chooses the wound type with its own rolls: forearm (part 3): 3 scratches, 12 lacerations, 9 bites in 24 reports; upper torso (6): 7, 9, 8; head (8): 7, 8, 9. No report of 72 left the victim unhurt (the victim wore only starting clothing:
  the chance of a protected, unhurt result depends on the clothing's defence, **not measured**). The distribution over the three types is close to even; the exact probabilities are **unconfirmed** (source gives chances that depend on attackers, side and traits). (run 20261105T002752Z-365331.) A report from a client that does not own the zombie changed nothing and cost nothing (run 20261105T001818Z-a69f68).
- **D6 Health is the server's.** In every case above the damaged health is the server object's value, and reaches the victim's client in the health, damage and injury packets (167 to 170) within 2 s; no client packet carries a health value (H1).
- **D7 What the other clients are told:** the server relays the hit report to the clients near the attacker with the server's own damage numbers ([packets-second-set](packets-second-set.md) C3); zombie bites are relayed unchanged.
- **D8 Not measured:** thrown weapons, grenades and explosives, vehicle hits on zombies and players (164, 165), hits on animals (158, 160 to 162), hits on structures (154, 163), a victim that dies (death and corpse packets 22, 53), friendly-fire rules, and the hit-statistics packet (176). All **source only** apart from the layouts of 154 and 158 in the packet spec.

### Runs

Scratch server and bots, results under `.local/golden/ownership/<run id>/` (events.jsonl, server.log), captures `.local/captures/net-<run id>/`: hitzombie 20261105T001518Z-882038; hitplayer and bite 20261105T001818Z-a69f68; antihit (debug server)
20261105T002310Z-50b029; speed 20261105T002645Z-88f249; bite2 20261105T002752Z-365331; items and chat 20261105T003037Z-99ad47; vehicle (debug) 20261105T003212Z-33effb; chat and passive 20261105T003621Z-12cd2f; chat2 20261105T003910Z-28027d; equip 20261105T004403Z-dbba15; capability 20261105T004445Z-45f62c;
target 20261105T004528Z-ceb7a8. Earlier runs (zombies, range, two, player, health, items) are in `own_run.py`; its `player` phase ran on a debug server (see P1).

### I. Items and containers

- **I1 The server owns world items and containers.** A world item added in the server on a loaded square next to the bot
  reached the bot as one "add item to map" packet (129, 1 packet).
- **I2 A move between containers is a transaction the server runs.** The client asks (120), the server accepts at once with a duration, performs the move when the duration is over and sends "done"; the other clients near it get the matching map-item packet for floor drops and pick-ups.
  The server rejects a request for an item that is not in the named source container, for another player's item and for a bag put into itself; it applies no distance rule to ordinary containers (an item 30 tiles away was picked up). Durations measured: 0.3 s, 1.0 s, 2.88 s, 7.2 s. Details and layouts:
  [anti-cheat](anti-cheat.md) T1 to T7, [packets-second-set](packets-second-set.md) I1, I2. (run 20261105T003037Z-99ad47.)
- **I3 Loot is generated by the server when a client first asks for a container** (134), and sent to the clients near it (125): **source only** for the trigger, packets in cap12.

### V. Vehicles

- **V1 Enter and exit are the client's request and the server's decision.** A bot within 7 tiles of the car entered it (the server's driver became the bot and 81 was relayed); from 9.16 and 37.14 tiles the server rejected it ([anti-cheat](anti-cheat.md) V1). Exit is accepted (82 relayed). (run 20261105T003212Z-33effb, debug server.)
- **V2 Authority over a driven vehicle (source only).** An empty vehicle is simulated by the server. When a player takes seat 0 with the engine running the server gives that player's client the authority: it sends the vehicle's physics (71, 72) and the server relays them to the others;
  when the driver leaves, the authority returns to the server. The server limits a driven vehicle's speed to the SpeedLimit option (70 by default). Not measured: the bot cannot drive (it sends no physics) and the engine was off in the run. Packets 69 to 74 and 77 to 80 have no codec.
- **V3 Hosted (listen) game: not measured.** A hosted game runs the same server code as a separate process started by the host's client, with the anti-cheat off unless the host sets it ([anti-cheat](anti-cheat.md) K8); the stock client was not available for a run.

## Quirks

Q077 (corrected): see P1 and [anti-cheat](anti-cheat.md) S1 to S3. Q088 (candidate): one jump counts several times against the speed limit.

## Ranges and edge cases

Zombies placed outside the loaded area do not exist for the bot; the first list after a connection comes after the player is
in the world; a bot that disconnects leaves its zombies without an owner until the next player comes in range.

## Randomness

None; zombie ids and positions come from the server's counter and the requested coordinates (zombies landed within 0.0 to 1.2
tiles of the requested square centre).

## Lua-visible API

`IsoZombie:getOwnerPlayer()`, `getOwner()` (a connection, no methods), `isRemoteZombie()` (false for a zombie with an owner,
true for one without in these runs), `getOnlineID()`, `getOnlinePlayers()`; `addZombiesInOutfit(x, y, z, count, outfit, femaleChance,
crawler, fallOnFront, fakeDead, knockedDown, invulnerable, sitting, health)`.

## Harness

`tests/oracle/ownership/net_run.py PHASE...` (phases `hitzombie`, `hitplayer`, `bite`, `bite2`, `target`, `antihit`, `speed`, `capability`, `items`, `equip`, `vehicle`, `chat`, `chat2`, `passive`; adds a logging proxy so each run is also a capture, sends hit and item packets built with
`tools/protocol/packets.py`, and reads the server's health and containers through the same Lua mod; `--debug` runs the server in debug mode).
`tests/oracle/ownership/own_run.py PHASE...` (phases `zombies`, `range`, `range2`, `two`, `player`, `health`, `items`), with the server
mod `PzrOwn.lua` that executes Lua given by the driver and writes the server's players and zombies every 2 s. Results under
`.local/golden/ownership/<run id>/` (events.jsonl, world.jsonl).
