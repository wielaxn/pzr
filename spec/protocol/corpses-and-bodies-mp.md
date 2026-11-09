# Corpses and bodies in multiplayer: death notices, burning, eating, reanimation, removal

Ledger ids: net.packet.064.animal_death, net.packet.092.burn_corpse, net.packet.097.eat_body, mp.vehicles.corpse.001 ...
Tier: exact (layouts), structural (flows not reproduced by bots), statistical (reanimation delay)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/protocol/corpses-and-bodies-mp.md"
Related: [pvp](pvp.md) P9 (death notice 22 and 53: layout and respawn), [sync-items](sync-items.md) K27 (131 add corpse, 133 remove corpse: item and map side), [corpses (save)](../save/corpses.md) (the body record), [sync-animals](sync-animals.md) AN1.8 and AN5 (animal death),
[sync-world-objects](sync-world-objects.md) O8 (object changes of a body: skeleton, rot stage, object id), [simulation-ownership](simulation-ownership.md) Z, [packets-second-set](packets-second-set.md) Z2 (zombie record, bit 32).

## Behaviour

Every death in a server game is made by the server. The server decides that a player, zombie or animal is dead, builds the **body** (a static object on the square with the dead character's inventory, clothing and a persistent **body id**), tells the clients near it with a death notice (22 player, 53 zombie, 64 animal) and, for bodies that are placed on a
square without a death (a body dropped by a player, an animal body from a hutch, a body taken out of a vehicle), with the add-corpse packet 131. A body is removed with 133 (picked up as an item, destroyed, cleaned up). A body may rise as a zombie later: the **server** schedules it and, when the time comes, replaces the body by a zombie
(the dead player's character becomes an ordinary zombie of the zombie population). A body can be burned (a fire on its square, requested by a client with 92) and can be eaten by zombies (97, the owner's client reports, the server relays). Nothing about a body is decided by a client except the requests 92 and 97 and the picking up, which is an item move (120).

## Rules

Source markers: `oracle <run>`, `capture` (genuine stock-server bytes in the recorded captures), `source only` (class E read, not observed; reason given).

### B. Bodies and death notices

- **CB1.1 The death head** (shared by 22, 53 and 64; [pvp](pvp.md) P9 gives the player and zombie forms with their inventory tail): position x y z f32; dead body id (i16 id, u8 type = 4); dead character (i16 id, u8 kind 0 unknown, 1 player, 2 zombie, 3 animal); killer (i16 id, u8 kind; -1 and 0 for none); angle f32 (radians, the facing of the body);
  fell on front bool; reanimate time f32 (world age in hours at which the body rises, -1 for never); index i16 (the position of the body in the square's static object list). 32 bytes. For 64 nothing follows (an animal body carries no inventory); for 22 and 53 the body's inventory follows: the container record ([item-records](../save/item-records.md) I1), then the worn items
  (count u8, per item: body location string, item index i16 into the container's saved item order) and the attached items (count u8, per item: attachment slot string, item index i16). The codec of the head is `tools/protocol/mp_codecs/vehicles.py` (`read_death_head`); the 704 genuine 53s and 6 genuine 22s of [pvp](pvp.md) P9 have this head. 64: source only (no animal died in a captured run).
- **CB1.2 The server sends the notice to the clients for which the body's square is relevant** ([replication](replication.md) R1.2), the dying player's own client included, reliable ordered on channel 0. A client never reports a death. For 64 the flow is: the animal's health reaches 0 on the server, the next animal record carries the dead flag (variables bit 2) at once to every client that sees the animal
  (a dying animal is sent without waiting for its timer, [sync-animals](sync-animals.md) AN2.2), the server creates the body, sends 64 to the clients near it and drops the animal from the animal list without a deleted entry. The client turns its animal into a body with the body id of the packet. oracle V3 (the 64 reached both bots; body id 3, animal 30745), source only for the order of the animal record and the packet.
- **CB1.2b What the server sends for a death it causes (V2, V3).** A zombie killed on the server with `Kill` (health 0): no 53 and no 131 to either bot, only the usual zombie traffic ([simulation-ownership](simulation-ownership.md) Z6); a player killed on the server (`setHealth(0)` then `Kill`): one **22 of 865 bytes to each bot** (32 byte head with body id 2, character 4 kind 1, killer -1 kind 0, angle 0.785, reanimate time -1.0, index 0, then an 833 byte inventory tail that starts with the container type string `inventorymale`), no 131 and no 133. The body existed on the square afterwards (`getDeadBody` found it). oracle V2, V3.
- **CB1.3 The body's contents.** A dead player's inventory, worn clothes and attached items become the body's contents on the server (and are what 22 carries, so that the body looks the same on every client); the body is marked explored so that no loot is generated in it. A zombie's body gets the loot the server rolled when the zombie died
  (the zombie's inventory), carried in 53. A dead animal's body holds nothing until it is butchered; the butcher products are made when the butchering action completes ([sync-animals](sync-animals.md) AN5.2). source only.
- **CB1.4 Body ids** are 16-bit values from the pool of the dead-body object ids; the id is chosen by the server when the body is created and is the handle used by 92, 133, the animal command 58 (butcher, grab) and the object change "objectID" of a body ([sync-world-objects](sync-world-objects.md) O8, change 17). The id travels with the notice, so every client uses the same.
- **CB1.5 Body upkeep.** The server ages bodies (rot stages, skeleton: object changes 14 to 16), removes them after the `Corpse...` cleanup options of the server, and stores them with the chunk. A body in a loaded chunk is part of the chunk's object list and is sent to a client that loads the chunk as part of the chunk data (not as 131). source only; [corpses (save)](../save/corpses.md) is the record.

### F. Burning (92)

- **CB2.1 Burn corpse, 92 (client to server, reliable, channel 0).** Player slot i16 (the sender's local slot), dead body id (i16 id, u8 type 4). The server finds the body by its id and the player by the slot (the slot must belong to the sender), and **starts a fire on the body's square when the player is within 1.8 tiles of the body** (energy 100); farther than that it logs a warning and does nothing.
  Unknown body id: warning "corpse not found", nothing. No reply is sent to the sender; the fire reaches the clients through the usual fire packets (203, 204, [sync-world-objects](sync-world-objects.md) O11) and the body burns away as a fire does (the body's container is destroyed with the square's fire damage). The client sends 92 when the player uses a lit torch or a lighter on the body from the context menu (in single player the fire is started by the client itself). source only (not run: the body of the player killed in V3 was out of the scripted order; the 1.8 tile rule is read from the source).
- **CB2.2 No anti-cheat counter** is attached to 92 beyond the consistency check (the player must be the sender's own); the 1.8 tile rule is the only limit. source only.

### E. Eating (97)

- **CB3.1 Eat body, 97 (both directions, reliable, channel 0).** Zombie online id i16, target kind u8 (0 stop eating, 1 a dead body, 2 a player); for kinds 1 and 2: on-knees bool, eat speed f32, state event delay f32; then for kind 1: body index i32 (the body's position in the square's static object list), square x y z f32; for kind 2: the eaten player's online id i16.
  Client to server: the client that owns the zombie reports each time a zombie starts or stops eating. The server finds the zombie by its id (an unknown id is logged and dropped), and relays **the received bytes unchanged** to every connection for which the zombie's position is relevant (the sender included). A receiving client finds the zombie by id and the body by the square and index (or the player by id)
  and puts the zombie in the eating pose at the given speed and state timer; kind 0 stops it. Nothing is applied on the server (the owner's client simulates the zombie, [simulation-ownership](simulation-ownership.md) Z2). 3 bytes for kind 0, 14 for kind 2, 28 for kind 1. Measured (V3): the stop form and the player form from the first bot, both for the id of a server-owned zombie, were accepted and came back unchanged to **both** bots (the sender too); the body form was not sent (source only). oracle V3.
- **CB3.2 What eating does to a body**: the body is consumed on the owner's client over time; its removal reaches the server as the usual body removal when the eating state ends (the owner's client asks with 133 only if its role allows it; otherwise the body stays, the server's cleanup removes it later). source only.

### R. Reanimation: dead players and zombies that rise

- **CB4.1 Who decides.** Only the server (and a single-player host). When a player dies the server decides whether the body will rise: with the sandbox option `ZombieLore.Transmission` = 1 (blood and saliva) or 2 (saliva): when the character was infected at death (infection stat at least 0.001 and not a fake infection); 3 (everyone): always; 4 (no transmission): never.
  For a body that will rise the server writes the world-age hour of rising into the body (the **reanimate time** of the death head) when it creates the body; the field is -1 otherwise. A zombie killed normally never rises (except fake-dead zombies that get up on their own).
- **CB4.2 The delay** is drawn when the body is created, from the sandbox option `ZombieLore.Reanimate` (the "Reanimate Time" option; default 3): 1 instant; 2 uniform 0 to 30 seconds; 3 uniform 0 to 1 minute; 4 uniform 0 to 12 hours; 5 uniform 48 to 72 hours; 6 uniform 168 to 336 hours (all in game time). The sum with the current world age is the reanimate time. source only (sandbox translations give the labels: Instant, 0-30 Seconds, 0-1 Minutes, 0-12 Hours, 2-3 Days, 1-2 Weeks).
- **CB4.3 Rising.** Each server update step every body with a positive reanimate time compares it with the world age; when it is reached the server removes the body and creates a zombie at its place with the body's appearance, clothes, inventory and mod data, facing as the body's angle, lying on the floor; a new zombie id is drawn from the zombie id pool (no id free: the body stays for the next step).
  The zombie is flagged as a reanimated player (health by the toughness option: 3.5, 1.8 or 0.5 plus 0 to 0.3 for the toughness levels 1 to 3). The server has a persistent list of reanimated players (written with the map saves). The reanimating body id travels in the zombie's update record: **bit 32 of the zombie record** ([packets-second-set](packets-second-set.md) Z2 m) is the body id: i16 id, u8 type 4
  (3 bytes), sent by the zombie synchronisation (48, 49) so that clients remove the body they have. The clients near the body get the zombie through the zombie packets; no packet announces the removal of the body except that bit and the later 133. source only.
- **CB4.4 The dead player is told** which zombie it became: the server sends the player an **object change "reanimatedID"** (character change 29, target kind 1, data: the new zombie's online id as i32) so that the dead player's client can follow the zombie with its death camera ([sync-world-objects](sync-world-objects.md) O8). The dead player's character stays "leave body" for 3,601 game seconds. source only.
- **CB4.5 Fake dead zombies and `reanimateNow`.** A body whose reanimate time is the current world age rises on the next step (the grapple/drag-down state uses it). A client never causes a rise. source only.

### D. Body handling commands

- **CB5.1 Command `addBody` of module `deadBody` (client command, Lua channel).** Argument `id` (the cache id of a dragged body); the server turns every body the sender is dragging with that id into a corpse item in the container chosen in the preceding timed action and sends the item to the container's viewers (`sendAddItemToContainer`). No capability. ([sync-world-objects](sync-world-objects.md) lists the `deadBody` module of `server/ClientCommands.lua`.) source only.
- **CB5.2 Permission to remove a body by 133** is by body kind: zombie, animal, player ([sync-items](sync-items.md) K27); the bots in V2 had no such roles except the admin.

## Ranges and edge cases

A body on an unloaded square is not announced (it is in the chunk file). A burn request exactly 1.8 tiles away is accepted (the test is `not greater than 1.8`); the boundary was not measured. A reanimate time in the past (server restarted after the time) makes the body rise at the first update step after the chunk loads. A body with a reanimate time in a chunk nobody has loaded does not rise until the chunk is loaded.

## Randomness

The reanimation delay is uniform in the intervals of CB4.2 (game hours); the toughness bonus is uniform 0 to 0.3 added to the health constants of CB4.3. No other randomness at the wire level.

## Lua-visible API

`IsoDeadBody:reanimateNow`, `reanimateLater`, `getReanimateTime`, `setReanimateTime`, `sendCorpse(body)`, `sendObjectChange` (reanimatedID), `IsoGameCharacter:burnCorpse` (client side sends 92), `ISDropCorpseIntoContainer`, `sendAddItemToContainer`. Events: `OnDeadBodySpawn`, `OnZombieDead`, `OnPlayerDeath`, `OnContainerUpdate`.

## Harness

`python3 tools/oracle/mp_vehicles_run.py ... hits corpses` (the corpse phase of the shared run), `tests/oracle/multiplayer/vehicles/check_vehicles.py` (codecs of 92, 97, 64 re-encode the packets the server produced or the bots built). Results in `.local/golden/multiplayer/vehicles/`.
