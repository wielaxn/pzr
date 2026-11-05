# Who simulates what in a server game

Ledger ids: net.own.zombies.001, net.own.player.001, net.own.health.001, net.own.items.001, net.own.vehicles.001          Tier: exact (rules), statistical (timing)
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

- **P1 The client owns its player's position, and the server accepts any value.** A bot that set its position 15, 60,
  150 and 400 tiles away in a single player update (packet 13) had that exact position in the server's player object within
  4 s every time, including 400 tiles away (outside every loaded chunk) and back; a bot moving at 8 tiles per second (5 times
  walking speed) for 10 s was at the matching place (80 tiles) at the end. The server sent no correction. So the
  server performs no speed or distance check in this configuration (default server options). (quirk Q077)
- **P2 The server relays the position** to other clients that can see the player (player update, packets 13/14): two bots saw
  104 player updates each in the same 40 s.

### H. Health and stats

- **H1 The server owns body health, hunger, thirst and the rest and pushes them.** Body-part health (169, every 0.5 s),
  player damage (167, every 2 s), stats (168, every 1 s) and movement injuries (170, every 2 s) are sent by the server; a
  change made in the server (30 damage added to a hand, the body's overall health from 100 to 97.0) reached the client in the
  next body-health packet: the first hand reading changed from 100.0 to 70.65 within the next 0.5 s, then recovered slowly
  (70.65, 70.70, 70.74, 70.79) as the server's healing ran. The client's own player update contains no health, and the
  server's value was not overridden by the bot's later updates.
- **H2 What the client reports** (a hit it takes or deals: packets 152 to 162, body damage update 24) is **source only**: the bot
  cannot produce valid reports, and the stock client was not available (the client lock was held by another run). Layouts of
  those packets are not decoded.

### I. Items and containers

- **I1 The server owns world items and containers.** A world item added in the server on a loaded square next to the bot
  reached the bot as one "add item to map" packet (129, 1 packet). Transfers between containers use item transactions (120,
  both ways); their handling (what the server accepts and rejects) is **source only**.

### V. Vehicles

- **V1 Not measured.** Vehicle physics is source only (the driver's client is believed to simulate and send physics 71/72,
  the server to relay it): a bot cannot drive, the stock client was not available, and the vehicle packets have no codec.

## Quirks

Q077: the server accepts any client position (P1).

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

`tests/oracle/ownership/own_run.py PHASE...` (phases `zombies`, `range`, `range2`, `two`, `player`, `health`, `items`), with the server
mod `PzrOwn.lua` that executes Lua given by the driver and writes the server's players and zombies every 2 s. Results under
`.local/golden/ownership/<run id>/` (events.jsonl, world.jsonl).
