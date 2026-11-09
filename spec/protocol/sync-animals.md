# Animals in multiplayer: packets 58-67, 160-162, 166, the animal command channel

Ledger ids: net.packet.058.animal_command ... net.packet.067.manage_animal_track, net.packet.160.animal_hit_player ... net.packet.162.animal_hit_thumpable, mp.animals.001 ...
Tier: exact (layouts, rules), statistical (rates)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/protocol/sync-animals.md"
Related: [replication](replication.md) R1, R2.9 (interest square, rates), [simulation-ownership](simulation-ownership.md), [animals (save)](../save/animals.md) A1, A2 (the animal record that a full animal carries), [sync-world-objects](sync-world-objects.md) O6.11 (the hutch sync object), O20 (feeding troughs, traps),
[sync-vehicles](sync-vehicles.md) (animals in trailers, 166), [corpses-and-bodies-mp](corpses-and-bodies-mp.md) (animal death, corpses), [anti-cheat](anti-cheat.md) H (hit checks).

## Behaviour

Farm and wild animals (cows, sheep, pigs, hens, roosters, rats and the other types of the animal definitions) are simulated **by the server alone**. On the dedicated server every animal is a local character; on every client it is a remote character that is moved toward the position the server last told it.
There is no client that owns an animal (the ownership packet 59 of the packet list is never sent by the game). The server tells a client about an animal in a stream of small per-animal records (the **animal record**, 60) inside the animal update packets 62 (unreliable) and 61 (reliable), only for animals within 60 tiles of the client's players, at a rate of about
one record per second per animal. When a client meets an id it does not know it asks (61 from the client) and the server answers with the animal's full state: the record plus the animal's save. Husbandry state (milk, wool, pregnancy, hunger, thirst, stress, age, weight, health, name, mother) travels in the same records.
Events that the stream cannot express (picking up, dropping, feeding by hand, loading a trailer, butchering, hutch moves) are broadcast by the animal command (58); death is announced by 64 and a corpse. Pens and hutches are objects (197 hutch body, trough entities) handled by [sync-world-objects](sync-world-objects.md).

Primitive types: [game-packet-envelope](game-packet-envelope.md) E2 (big endian, strings E2.7). An "animal id" is an i16 (the online id; -1 none). Source markers as in [sync-vehicles](sync-vehicles.md): `capture` (genuine stock-server bytes in the recorded captures), `oracle <run>` (stock server and bots), `source only` (class E read).
Packet counts in the captures: 62: 4,322; 61: 216 (server) and 213 (stock-client requests); the other types have no genuine sample. Codecs: `tools/protocol/mp_codecs/animals.py`, checker `tests/oracle/multiplayer/animals/check_animals.py` (all 4,751 captured packets decode fully and re-encode byte for byte).

## Rules

### W. Wire layouts

- **AN1.1 Animal update, 62 (server to client, unreliable, channel 7) and 61 (reliable, channel 7; server to client with the same body).** Three lists in this order: **deleted** ids (count i32, then i16 each), **full animals** (count i32; per animal: id i16, save length i32, the animal record, then the animal's save bytes of that length), **updated** animals (count i32; per animal: id i16, the animal record).
  The deleted list is the same for every connection in the step. The full-animal list answers the connection's pending requests (AN2.5). 4,322 + 216 packets decode fully; the most animals in one captured packet: 5 updated, 3 full; the largest captured packet 3,564 bytes (a full hen with its save, 2,439 for the reliable form). capture.
- **AN1.2 Animal request, 61 (client to server, reliable, channel 7).** deleted ids (count i32 then i16 each; only honoured for a role with the animal-cheats capability) then requested ids (count i32 then i16 each). The stock client asks for up to three animals at a time (71 packets asked for 101 animals in cap12, 10 to 14 bytes each). capture. The same packet is sent for 62 in the other direction by no one (62 is server to client only).
- **AN1.3 The animal record** (called the animal packet in the game; fields in this order):

  | Field | Type | Meaning |
  |---|---|---|
  | flags | i16 | 1 always set, 2 idle action follows, 4 init (type and breed follow), 8 alerted, 16 pregnant, 32 can give milk, 64 has wool, 128 acceptance follows, 256 custom name follows, 512 mother follows, 1024 debug info (maximum milk) follows, 2048 fertilised, 4096 last impregnation follows. Combination `6` (flags & 6 nonzero) means the square follows. |
  | variables | u8 | bit 1 lying on the floor, 2 dead, 4 running, 8 attacking. Seen: 0 (5,521), 4 (1,475). |
  | state | u8 | the movement-state number of the zombie state list ([packets-second-set](packets-second-set.md) Z2 l, extended by the animal states 32 alerted, 33 death, 34 eating, 35 hutch, 36 trailer, 37 walk, 38 zone; counted from the declared list, **source only**); every captured animal record has 0 (idle) |
  | location | u8 | 0 in the world, 1 in a hutch, 2 in a vehicle (trailer), 3 in a container (carried as an item), 4 on a butcher hook. Seen: 0 (5,765), 2 (1,231) |
  | if location 2 | vehicle id i16 | the trailer |
  | if location 1 | nest box i8, hutch position i8 | -1 when not applicable (an animal sits either in a position or a nest box) |
  | prediction | see below | where the animal is and where it is going |
  | if flags & 2 | idle action string | name of the idle animation action |
  | if flags & 4 | type string, breed string | for example `hen` and `rhodeisland`, `rat` and `grey` |
  | if flags & 6 | x i32, y i32, z i8 | the square the animal stands on (always present in records of the stream: flags 1 alone means no square) |
  | if location is not 4 and flags & 32 | milk quantity f32, time of last milking i64 | |
  | if flags & 64 | wool quantity f32 | |
  | if flags & 128 | acceptance i8 | the player-specific acceptance of the receiver, 0 to 100 |
  | if flags & 16 | pregnancy time i32 | |
  | if flags & 256 | name string | the custom name |
  | if flags & 512 | mother i16 | the mother's animal id |
  | if flags & 1024 | maximum milk f32 | |
  | if flags & 2048 | fertilised time i32 | |
  | if flags & 4096 | last impregnation i8 | for males |
  | if location is not 4 | age i32, weight f32, stress i8, thirst i8, hunger i8, health i8 | age in days; stress, thirst, hunger, health in hundredths (0 to 100) |

  Prediction (the movement block): type u8 (0 stay at the position, 1 walk straight at the given speed and direction, 2 path-find: two more f32 follow), x y z f32, facing angle f32 (radians), move direction f32 (radians), speed f32 (tiles per second), distance u8 (the distance the animal is expected to cover, in eighths of a tile, so the walk
  lasts distance / (speed x 8) seconds), and for type 2 the next path point x y f32. Seen prediction types: 0 (5,396 records), 1 (1,600). Flag sets seen: 1 (5,472 records), 3, 129, 131, 513, 641, 1153, 1217, 5249, 5251, 5313, 5315. capture.
- **AN1.4 What the optional fields depend on (server side).** The record sent to a connection is built for that connection: acceptance (128) is added when one of the connection's players is within **20 tiles Manhattan** of the animal or has the animal-cheats capability; for such a receiver also milk (32) and wool (64) when present; pregnancy (16) and fertilisation (2048)
  when the receiver's Husbandry skill is above 2 (or cheats); the last impregnation of a male (4096) when the skill is above 3; the maximum milk (1024) only with cheats. Name (256) and mother (512) are sent whenever they exist. A record whose animal hangs on a hook (location 4) ends after the idle action, type/breed and square. source only for the skill thresholds (the captured receivers were debug players: flag sets 1153, 1217,
  5249 contain 128 and 1024).
- **AN1.5 Animal command, 58 (server to client, reliable ordered, channel 1; clients with the animal-cheats capability may send type 14).** Type u8, flags u8, animal id i16; for type 14 (update genome): gene count i32 and that many gene saves ([animals (save)](../save/animals.md)); for every other type: player online id i16 (-1 none), vehicle id i16, object (kind u8: 0 none; 1: object index i16, x i32, y i32, z u8), dead body id (i16 + u8 type 4),
  x i32, y i32, z i32, item id i32 (-1 none) and, only when the id is not -1, the item as a sized item (i32 length + item save). Types: 0 none, 1 add animal from hands in trailer, 2 add animal in trailer, 3 remove animal from trailer, 4 remove and grab animal from trailer, 5 attach animal to player (flags bit 1 = detach), 6 attach animal to tree (flags bit 1 = detach),
  7 pick up animal, 8 butcher animal, 9 feed animal from hand, 10 hutch grab animal, 11 hutch grab corpse, 12 drop animal, 13 hutch remove animal, 14 update genome, 15 pick up animal from trap. See AN4. source only for all (no genuine sample), the bytes for 14 are the only form a client sends.
- **AN1.6 Animal event, 63 (both directions, reliable, channel 7).** Event u8 (0 alerted, 1 climb fence, 2 eating), animal i16, alerted player online id i16 (-1 none), x y z f32, parameter string (empty), alerted bool. Event 0 carries the alerted flag and the player who alerted the animal; event 1 the square before the fence; event 2 the square whose grass is eaten. A client sends it when its own animal logic notices the event; the server checks that the animal exists, then relays the received bytes to every fully connected connection that is relevant to the animal and from which the animal can be seen, **except the sender** (except for event 2, which also goes back to the sender). Measured: the first bot sent event 0 for the cow, the second bot received exactly one 63, the first none. oracle V3.
- **AN1.7 Animal ownership, 59 (server to client).** Two id sets (count i32 then i16 each, owned then deleted); the client removes the animals in the deleted set. **Nothing in the game sends it** (no sender found in the game's code), so it never appears on the wire. source only.
- **AN1.8 Animal death, 64 (server to client, reliable ordered, channel 0).** The death head shared with the player and zombie death packets: position x y z f32, dead body id (i16 id + u8 type 4), the dead character (id i16 + kind u8: 0 unknown, 1 player, 2 zombie, 3 animal), the killer (id i16 + kind u8), angle f32 (radians), fell on front bool,
  reanimate time f32 (world age in hours, -1 for none), index of the body in the square's list i16. No inventory follows for an animal (a zombie or player death packet appends the dead body's inventory). See AN5. oracle V3 (a genuine 64 of a killed cow decodes and re-encodes).
- **AN1.9 Animal tracks.** 65 request (client to server, reliable): the sender's local player slot i16. 65 answer (server to client): player online id i16, then the track record (animal type string, track type string, x i32, y i32, has-direction bool, [direction i32, an index in the compass list N, NW, W, SW, S, SE, E, NE], time added i64 (world minutes since start), added-to-world bool) and, for a track that lies on the ground as an item, the item id i32.
  66 add track (server to client, reliable): x i32, y i32, z u8, track record; the client puts a track object on that square. 67 manage world-map track (server to client; sent to the clients with the animal-cheats capability): added bool; if added the track record, else x i32, y i32 (remove the track at that position from the map). The 65 request of a bot standing in the scratch world got no answer within 2 s (no tracks near it), oracle V3; the layouts are the track record's save order, source only (no tracks existed in the scratch world).
- **AN1.10 Animal hits, 160, 161, 162 (server to client, reliable ordered, channel 0).** 160 animal hits player: attacker animal id i16, the victim as a full player body ([packets-second-set](packets-second-set.md) C2 attacker body), ignore-armour bool, damage f32 (at most 100). 161 animal hits animal: attacker animal i16, victim animal i16, ignore bool, damage f32. 162 animal hits thumpable: attacker animal i16, square as three f32 (x, y, z), object index i32.
  Sent by the server (never by a client) to the clients near the attacking animal, once per attack. source only (no attack was provoked in V3; the layouts also appear in pvp.md P11).
- **AN1.11 Vehicle hits animal, 166 (client to server, reliable ordered).** Attacker (the driver) as a player body, vehicle i16, animal i16, vehicle damage record: [sync-vehicles](sync-vehicles.md) VE5.1. The server kills the animal (health 0). A hit from a player who is not the driver of that vehicle, or farther than 10 tiles from the animal, is rejected (VE5.3).

### S. The update stream (who gets which animal, how often)

- **AN2.1 Eligible animals.** For each connection the server considers each animal once per server step, but only animals **within 60 tiles Chebyshev** of one of the connection's players' reported positions ([replication](replication.md) R1.2 gives 64 for the relevance square, this one is `(range - 2) x 10` where the range is 8 chunks: 60 tiles, inclusive) are sent. The measured boundary is in AN2.6. An animal that
  is outside the distance is simply not mentioned; the client keeps it where it was. oracle V3 (AN2.6), source for the formula.
- **AN2.2 Rate per animal.** The server keeps a timer per (connection, animal): **800 ms** when one of the connection's players is within **30 tiles Manhattan** of the animal ("on screen"), **1000 ms** otherwise. The timer is checked once per server step (every 100 ms), so measured gaps are 0.8 to 0.9 s and 1.0 to 1.1 s. In addition an on-screen animal that has **left the square** its last record named is sent at once in the next step (an extra update).
  A dying animal (health 0) is sent to every connection that finds it relevant, at once. capture: per-animal gaps over 13 captures: median 0.9 to 1.1 s, 10th percentile 0.8 to 1.0 s, minimum 0.09 s (extra updates); oracle V3 for the two intervals (AN2.6b).
- **AN2.3 One packet per connection per step.** All animals due in a step are put in one packet (at most 150 animals counting the requested ones; animals over the limit wait in a pending list that is sent in a second packet of the same step). Nothing is sent when all three lists are empty. In the captures 1 to 5 animals per packet.
- **AN2.4 Reliable twin.** Every 2.0 s one step sends its packet as 61 (reliable) instead of 62 (unreliable): the animals due in that step are carried reliably; the other steps use 62. Captured gaps of the server's 61: median 2.1 s (2.0 to 2.1 s in the busier captures, up to 18.6 s when no animal was due).
- **AN2.5 Requests and full animals.** A client that receives a record for an animal id it does not know, or receives an update with a location it cannot place, adds the id to its request set and sends 61 with the ids at the end of the update. The server answers the request in its next update packet (62 or 61) in the **full animals** list: id, record built with flags 6 (init and square), and the animal's complete save ([animals (save)](../save/animals.md)). The client builds the animal from
  the type and breed of the record and the save, puts it in the world, a hutch, a trailer or nowhere (location 3) as the location says, and from then on moves it by prediction. A client that cannot place an animal yet (the square, hutch or trailer of the record is not loaded on the client) keeps asking: in the stock-client capture cap12 three hens (ids 10357 to 10359, location 0) and two rats (10355, 10356) were requested about once per second for 70 s (101 requests for 5 ids) and each request was answered with a full animal. A bot that never requests never gets a full animal. capture (cap12: 101 requests, 101 full animals in 62 and 61).
- **AN2.6 Distance ladder (V3, run 20261108T043608Z-1713f4).** Frozen ewes were placed east of the first bot at Chebyshev distances 40, 52, 56, 58, 59, 61, 62 and 64 tiles (the second bot stood 3 tiles from the first): the animals at 40 to 59 tiles each produced 22 to 27 records in 25 s to both bots; the animals at **61, 62 and 64 produced none**. So the cut-off lies between 59 and 61 (60 inclusive by the source). oracle V3.
- **AN2.6b Rate (V3).** Animals within 30 tiles Manhattan of a bot (cow at 12, sow at exactly 30): gaps median **0.898 s**, minimum 0.797 s, 90th percentile 0.904 s; animals farther (ewe at 35, ewes at 41 to 59): median **1.01 to 1.10 s**, minimum 0.99 s. The timers are 800 and 1000 ms and the step is 100 ms, so the effective gaps are 0.9 s and 1.1 s. 27 records per 25 s for a far animal. oracle V3.
- **AN2.6c The 150 limit (V3).** 168 hens were put down in a 12 x 14 block (175 animals in range): the first packet had **exactly 150** animals (6,817 bytes), the rest followed in the next steps (19, then 39 in the steps 0.09 and 0.19 s later); once all animals were known a cycle of about 0.8 s sent 100 to 115 records in one packet, and every second packet in between 10 to 30. The largest packet 6,817 bytes. The surplus of a full step is not sent in the same step; it waits for the next step. The reliable twin 61 came at 1.7, 3.8, 5.9, 8.0 s (2.1 s apart). oracle V3.
- **AN2.7 Movement on the client.** A remote animal is moved by the prediction of its latest record: type 0 holds it (and snaps it when it is more than a small distance off), type 1 walks it toward the point `position + speed x direction x distance/8 ...` at the packet's speed, type 2 path-finds to the next path point. A record that says dead with the animal more than 0.2 tile from the stated position moves the animal to the position first and switches collision off for 5 s.
  The speed is scaled by 0.9 to 1.1 depending on the stated speed. source only (client behaviour).

### O. Ownership and simulation

- **AN3.1 The server simulates every animal**: movement, eating, drinking, growth, pregnancy, laying eggs, fleeing, attacking, dying. Clients send no animal positions. A client may tell the server only through events (63), requests (61) and the Lua channel (section C). oracle (animals on a bot's screen never moved by bot input; no c2s record exists).
- **AN3.2 Spawn.** Animals come from the animal zones and the population manager (wild and farm animals placed when chunks load, migration groups), from the Lua function `addAnimal` followed by `addToWorld` (the shipped admin command `animal add` does this), from births and hatching, and from the carried animal items. The server assigns the id when the animal enters the world (16-bit values: 10355 to 10359 for the five animals of the stock map's farm in the stock-client capture, 25095 for the first Lua-spawned animal of V2 and 30745 to 30755 in V3, 32392 the highest seen; the allocation order is not monotonic).
  The client learns of a new animal only through the stream (AN2.5). When an animal is removed from the world on the server (despawn, picking up, butchering, the `animal remove` command) its id goes in the **deleted** list of the next packet to every connection; a dead animal is not listed (it leaves through the death packet).
- **AN3.3 Late joiner.** There is no join-time dump: the stream already contains every animal within 60 tiles within about a second, and the new client requests the ones it does not know. V3: a third bot joined (without chunks) while 8 animals and the hens existed and received 17 unreliable and 1 reliable animal packets in 8 s, with 70, 75, 84 and 87 around them. oracle V3.
- **AN3.4 Animals in vehicles.** An animal in a trailer is carried by the vehicle; each server step the vehicle writes its position to the animal and the animal is flagged for sending at the vehicle's own animal timer. The record then has location 2 and the vehicle id; the client adds the animal to the trailer's list. 1,231 captured records have location 2, all for vehicle 253 in capture net-20261108T035446Z-4bc6a6 (a trailer towed by vehicle 254, packet 73). capture.

### P. Pens, hutches, troughs, products

- **AN4.1 Hutches** are sync objects: the hutch body of the sync-iso-object packet 197 ([sync-world-objects](sync-world-objects.md) O6.11: door open, egg hatch open, hutch dirt, nest box dirt, nest boxes with eggs as sized food items). The server re-sends each hutch to every connection every **3.5 s** while animals are inside or the number of animals inside changed, and immediately when dirt changes. The animals inside a hutch are in the stream with location 1
  (nest box or position); the hutch's `removeAnimal`, `addAnimalInside` and `killAnimal` Lua calls on the server change the hutch and the next hutch sync tells the clients. The Lua client commands `hutch.dirt` and `hutch.nestBoxDirt` (AN6) are server-to-client commands that set the dirt on the client's copy.
- **AN4.2 Eggs** are laid by the server into the nest boxes (a hen's egg item appears in the nest box food list and in the next 197); collecting an egg is an item move (120) or a timed action ([sync-items](sync-items.md)); eggs hatching make a new animal (a new id in the stream).
- **AN4.3 Milk and wool** are fields of the record (flags 32 and 64) of the animal that has them; milking and shearing are net timed actions that run on the server (`ISMilkAnimal`, `ISShearAnimal`); after each milking step the server also sends the Lua server command `animal.setMilk` (id, value) and after a drink `animal.setThirst` (id, value) — **the shipped client has no handler for either**, so they have no effect; the record carries the values.
- **AN4.4 Feeding troughs** are entities with a fluid container or an item container (`IsoFeedingTrough`); their contents arrive with the entity packets (301, 302) and the `feedingTrough` global object system (144) ([sync-world-objects](sync-world-objects.md) O20, O40, O41). The debug commands of the `feedingThrough` client module (addWaterDebug, removeWaterDebug, addFoodDebug, removeFoodDebug, role capability animal-cheats) change the trough on the server and send the entity sync.
- **AN4.5 Eating** of grass by an animal sends event 2 (63) to every connection that sees the animal, the server removes the grass on the square, and clients add the eaten-grass overlay. source only (no animal was seen eating in V3).

### C. Client and server commands (module `animal`, `hutch`, `animalCorpse`, `feedingThrough`, `deadBody` of the Lua channel 198)

Client commands run in `server/ClientCommands.lua` (`OnClientCommand` of the shipped Lua); every command of module `animal` marked "cheat" needs the role capability **AnimalCheats** (a role without it gets a console line `animal.<name> The player's access level is not sufficient to perform this action` and no effect). Arguments are in an E4.2 table.

| Module.command | Args | Effect on the server | Needs cheats |
|---|---|---|---|
| animal.add | type, breed (name), x, y, z, skeleton | creates the animal and adds it to the world | yes |
| animal.addBaby | id | adds a baby to the animal | yes |
| animal.addEgg, animal.forceEgg | id | lays an egg now | yes |
| animal.remove | id | removes the animal (a deleted-list entry follows) | yes |
| animal.removeFromHutch | id | takes the animal out of its hutch (command 13 is broadcast) | yes |
| animal.removeEggFromNestBox | x, y, z, nestIdx | removes the eggs of a nest box and syncs the hutch | yes |
| animal.forceHutch, animal.forceWander, animal.forceSit | id | puts the animal in a hutch / makes it wander / sit | yes |
| animal.hutch | type, breed, x, y, z, index | creates an animal inside a hutch (position index or a nest box) | yes |
| animal.invincible | id | toggles invincibility | yes |
| animal.kill | id (and index, x, y, z for a hutch) | kills the animal; sends the server command `animal.kill` (id) to all (no client handler) | yes |
| animal.killInTrailer | vehicle, id | kills an animal in a trailer | yes |
| animal.setWool, animal.setMilk, animal.setStress, animal.setAge, animal.setHunger, animal.setThirst | id, value | sets the field | yes |
| hutch.dirt, hutch.nestBoxDirt | x, y, z, dirt | sets the dirt on the server and sends the same command to all clients | no |
| feedingThrough module: addWaterDebug, removeWaterDebug, addFoodDebug, removeFoodDebug | x, y, z (, fluidTypeStr) | trough contents (debug) | yes |
| deadBody module: addBody | id | puts a dragged body the player was carrying into the container | no |

Measured (V3, admin account on a debug server): `animal remove` for the sow 30747 removed it on the server (`getAnimal` returned nothing) and the next 62 carried `deleted = [30747]`; `animal add` (hen, breed rhodeisland, x, y, z, skeleton false) created a hen that appeared in the stream; the same `animal add` from the plain player was refused with the console line `animal.add The player's access level is not sufficient to perform this action` and no animal appeared. The server sent no `vehicle` or `animal` Lua command packet in answer to either. oracle V3.

Server commands received by the client (`client/ServerCommands.lua`): `animal.removeDung` (x, y, z, radius: removes dung on a block of squares), module `animalCorpse`: commands `butcher` and `getBones` (onlineID, corpse), `hutch.dirt`, `hutch.nestBoxDirt` (x, y, z, dirt). The server Lua functions that broadcast an animal command (58) are `sendAddAnimalFromHandsInTrailer`, `sendAddAnimalInTrailer`, `sendRemoveAnimalFromTrailer`,
`sendRemoveAndGrabAnimalFromTrailer`, `sendPickupAnimal`, `sendPickupAnimalFromTrap`, `sendButcherAnimal`, `sendFeedAnimalFromHand`, `sendHutchGrabAnimal`, `sendHutchGrabCorpseAction`, `sendHutchRemoveAnimalAction`, `sendCorpse`; `sendAnimalGenome` is the client's way to send type 14.
All 58 broadcasts go to the clients near the position given (the trailer, the player or the body), not to everyone.

### D. Animal death and corpses

- **AN5.1 Death.** An animal dies when its health reaches 0 (damage, the `kill` command, a vehicle hit, starvation). The server then sets its dead flag so that the next record carries variables bit 2, creates a corpse and sends the death packet 64 to the clients near the body. The client's animal becomes a corpse with the **object id** of the packet (so that 133 and the butcher commands find it), the animal's inventory is not carried,
  and the animal is removed from the animal stream (it is not listed as deleted). The corpse then follows the corpse rules ([corpses-and-bodies-mp](corpses-and-bodies-mp.md) B): saved with the square, rots (object changes 15, 16), is removed by 133 or by the server's cleanup. oracle V3: `setHealth(0)` on the server cow produced one **64 to both bots** (body id 3, type 4; character 30745 kind 3; killer -1 kind 0; angle 1.5708; fell on front 0; reanimate time -1.0; index 0), no more records for that animal afterwards, and no 131. source only (hook, butcher).
- **AN5.2 Butchering** is a net timed action (`ISButcherAnimal`) completed on the server; the Lua server command `butcher` of module `animalCorpse` asks the client of a player to start the action on a corpse; the products are items in the usual item packets.

## Ranges and edge cases

Zero animals: no packet. More than 150 animals due in a step: the surplus waits for the second packet of the same step. An animal id above 32,767 cannot exist. An id the server no longer has, requested by a client, is skipped (the request is dropped silently). A request from a client for an animal outside the 60-tile distance is answered like any other (the full list is not distance-filtered).
Animals in unloaded chunks do not exist on the server (virtual animals of the population manager are not on the wire).

## Randomness

None at the wire level. Server-side randomness (movement, births, eggs, fleeing) belongs to the animal behaviour specs ([animals (save)](../save/animals.md) and the animals ledger rows).

## Lua-visible API

`addAnimal`, `getAnimal(id)`, `removeAnimal(id)`, `AnimalDefinitions.getDef`, `getHutch(x, y, z)`, the `send...` functions of section C, `sendServerCommandV`, `IsoAnimal:getOnlineID`, `getData():getMilkQuantity`, `setMilkQuantity`, `setWoolQuantity`, `getBehavior():setBlockMovement`, `setHealth`, `isDead`.

## Harness

`python3 tools/oracle/mp_vehicles_run.py setup ... animals` (the animal phase of the shared vehicle and animal run), `python3 tests/oracle/multiplayer/animals/check_animals.py` (codec re-encode on the genuine packets), `python3 tools/oracle/mp_cap_samples.py` (extract). Results in `.local/golden/multiplayer/animals/`.
