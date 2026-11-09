# Vehicles in multiplayer: packets 68-86, 88, 164-166, the vehicle command channel

Ledger ids: net.packet.068.vehicle_request ... net.packet.088.helicopter, net.packet.164.vehicle_hit_zombie ... net.packet.166.vehicle_hit_animal, mp.vehicles.001 ...
Tier: exact (layouts, rules), statistical (rates, delays)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/protocol/sync-vehicles.md"
Related: [simulation-ownership](simulation-ownership.md) V1 to V3 (who simulates), [anti-cheat](anti-cheat.md) V1 to V3 (enter distance), [packets-second-set](packets-second-set.md) V1 to V3
(81, 82, 83, 76 layouts), [replication](replication.md) R1, R2.10, R4.3 (interest square, rates, late joiners), [sync-world-objects](sync-world-objects.md) (the Lua command channel 198),
[vehicles-players](../save/vehicles-players.md) D2, D3 (the vehicle record that a full update carries), [item-records](../save/item-records.md) (item saves), [corpses-and-bodies-mp](corpses-and-bodies-mp.md).

## Behaviour

A vehicle is a world object that the dedicated server owns. It creates it (a chunk load, a spawn zone, a Lua call), gives it a 16-bit id, keeps it, saves it (vehicles.db) and decides what every client may know about it.
Clients never create a vehicle on their own: they learn of one from the server's vehicle update (70), find the id unknown, ask for a full update (68, flag 1) and build the vehicle from the full update (69).

What a vehicle is made of for the wire: a **position block** (where it is, its orientation and speed, wheel states), an **engine state**, **lights**, **sounds** (horn, alarm, back-up beeper, light bar),
**properties** (key, hotwire, colour, rust, blood, skin, alarm flag), **parts** (a list indexed by the part's position in the vehicle's script; each part may have an installed item, a condition, a door,
a window, a container content amount, mod data, a shown-model flag) and the **passengers** (one online id per seat).
The server sends changes as a vehicle update (70) with a flag word that says which of these sections follow. The sender of a change is always the server; a client asks for a change by a Lua command
(`vehicle` module, section C), by a timed action that runs on the server, or by one of the small packets (enter, exit, switch seat, towing through Lua, collide).

Who simulates the movement: the server while nobody drives (the vehicle then stands still unless pushed), and the **driver's client** while a player sits in seat 0 with the engine running.
The driver's client sends the vehicle's physics (71 reliable form, 72 unreliable form) and the server stores it and relays it to the other clients near the vehicle. Section A states who has the authority and how it moves.
A vehicle that is towed follows the towing vehicle: it has the same authority and the physics packet of the tow vehicle drives both.

Primitive types and the 0xFF end markers: [game-packet-envelope](game-packet-envelope.md) E2. All numbers are big endian. Strings are the E2.7 form. Part indices are one byte (the position of the part in the
vehicle's script part list, 0 to 254; 255 ends a list). A "vehicle id" is an i16; -1 means no vehicle.

## Rules

Source markers: `oracle <run id>` (a stock server and bots, or recorded stock-client traffic), `capture` (genuine stock-server bytes from the recorded captures, `.local/captures`), `source only` (class E read, not observed;
the reason is given). Runs (stock dedicated server in debug mode, protocol bots, `tools/oracle/mp_vehicles_run.py`): **V1** = 20261108T040745Z-96a08a, **V2** = 20261108T042654Z-7186fe (helicopter, late joiner, server-side kills), **V3** = 20261108T043608Z-1713f4 (commands, drive, towing, range, hits, animals, corpses).
Genuine packet counts in the recorded captures: 70: 42,626; 69: 7 (all parse with the vehicles.db reader); 68: 522 (stock client); 75: 706; 73: 2; 76: 13; 88: 51; 84: 2; 86: 108; the server's relays of bot packets (71, 72, 78, 80) come from V1 and V3.

### W. Wire layouts

- **VE1.1 Vehicle head.** Packets 69 and 70 begin with the vehicle id (i16) and the vehicle's position (x, y, z as three f32; z is the physics height, about 0.33 for a car at rest on the ground, not the floor number). The receiver uses the
  position to find the square the vehicle stands on; when that square is not loaded the update is ignored (and for 70, a vehicle that is known but stands on no loaded square is dropped from the client's world). capture.
- **VE1.2 Vehicle request, 68 (client to server, reliable, channel 0).** Count i16, then count pairs (vehicle id i16, flags i16). 522 captured requests, all 6 bytes (one pair). Flags: **1** full update wanted; **2** the client's own
  physics copy differs by more than 0.05 tile in x or y from the server's last known position, send the position again (**the server ignores this flag**, see VE1.3); **16384** presence and passenger check. The stock client sends a 16384 request for **every vehicle it knows once per second**
  (median gap 0.998 s and 0.999 s in the two stock-client captures, 516 requests) and a flag-1 request when it receives an update for an id it does not know (6 requests). capture (cap11, thr2).
- **VE1.3 What the server does with a request.** For each pair whose vehicle exists: flag 16384 means "tell me if this vehicle is no longer relevant to me": when the vehicle's position is outside the connection's relevance square
  ([replication](replication.md) R1.2) the server answers with a vehicle remove (76) and the client forgets the vehicle; otherwise nothing is added (the passenger list goes out once per second anyway, VE2.3).
  Flag 1 is OR-ed into the connection's pending flag word for that vehicle and answered with a 69 at the next visit (VE2.1); the word is reduced to bit 1 before every visit, so **a flag 2 request is thrown away**: V3 sent 68 with flag 2 for a vehicle 3 tiles away and the next packets were the ordinary heartbeats, no position block (and none of the 47,502 captured updates has flag 2). A 68 for a vehicle that is not relevant to the sender (any flag but 16384) gets no answer at all (V3: flag 1 from 90 tiles away: nothing). A pair that names an unknown vehicle is ignored. oracle V3.
  The 76 for a far vehicle came 10 ms after the 16384 request (V3: 0.01 s).
- **VE1.4 Vehicle update, 70 (server to client, reliable ordered, channel 0).** Head (VE1.1), flags u16, length u16 (the bytes of the sections that follow, not counting the end marker), the sections named by the flags in the fixed order of VE1.6, then
  the end marker 0xFF. The smallest packet is 19 bytes (flags 0, no sections); the usual one is the passenger heartbeat (flags 16384): 19 + 2 per seat bytes (27 for a four-seat car, 40,248 of the 42,626 captured packets).
  Flag bits: 1 full (never set on a 70; it asks for a 69), **2** position block, **4** engine, **8** lights, **16** part mod data, **32** part used delta, **64** part models, **128** part item, **256** part window, **512** part door,
  **1024** sounds, **2048** part condition, **4096** properties, **8192** authorization, **16384** passengers. A receiver reads the sections in the order of VE1.6 and checks that the byte count matches the length field and that the end marker is 0xFF
  (a mismatch is reported and the rest is skipped by the length). 42,626 of 42,626 captured packets decode and re-encode byte for byte (`tools/protocol/mp_codecs/vehicles.py`, checker `tests/oracle/multiplayer/vehicles/check_vehicles.py`).
- **VE1.5 Position block** (flag 2 in 70; also inside 69): length u16, then time i64 (the sender's simulation clock in milliseconds, see VE4.2), x y z f32, orientation quaternion x y z w (4 x f32), linear velocity x y z (3 x f32),
  engine speed f32, throttle f32, wheel count i16, then per wheel steering, rotation, skid, suspension length (4 x f32), then 0xFF. A four-wheel car: length 122, block 125 bytes. The z of the block is the physics height. capture (full updates of
  cars: 4 wheels in all 7).
- **VE1.6 Sections of 70, in body order** (the order is not the numeric order of the flags):

  | Order | Flag | Section | Layout |
  |---|---|---|---|
  | 1 | 2 | position | VE1.5 |
  | 2 | 4 | engine | state u8 (0 idle, 1 starting, 2 retrying start, 3 start success, 4 start failed, 5 running, 6 stalling, 7 shutting down), quality i32, loudness i32, power i32; for state 4 and 7 one more u8 reason (0 engine condition low, 1 engine not working, 2 engine quality low, 3 no power, 4 out of fuel, 5 script reloaded, 6 turned off). Seen: states 1, 3, 5 with quality 100, loudness 54, power 4000 for a new CarNormal. oracle V1 |
  | 3 | 4096 | properties | hotwired bool, hotwire broken bool, regulator speed f32, previously entered bool, key in ignition bool, keys container id i32 (-1 none), key on door bool, has key bool, [sized item: i32 length + item save of the key], rust f32, blood intensity front, rear, left, right (4 x f32), colour hue, saturation, value (3 x f32), skin index i32, alarmed bool. Seen: keys container -1, hue 0.15, saturation 0.0255. oracle V1 |
  | 4 | 8 | lights | headlights on bool, stop lights on bool, light count u8, one bool per light part (headlight active) |
  | 5 | 1024 | sounds | flags u8 (1 alarm sounding, 2 alarm active, 4 horn on, 8 back-up beeper on), [alarm start time f64 when flag 2], light bar lights mode u8, light bar siren mode u8 |
  | 6 | 2048 | part condition | part count u8, byte length u16, count x (part u8, condition i32), 0xFF |
  | 7 | 16 | part mod data | part count u8, byte length u16, count x (part u8, length u16, Lua table E4.1 of the part's mod data), 0xFF. Seen: heater part 9, table {temperature = 30.0} (`00 00 00 01 00 00 0b "temperature" 01 40 3e 00...`). oracle V1 |
  | 8 | 32 | part used delta | part count u8, byte length u16, count x (part u8, f32 fill fraction of the part's drainable item), 0xFF |
  | 9 | 128 | part item | repeated: part u8 (255 ends), has item bool, [sized item]. A removed item is a part with has item 0. After a tire part changes, the wheel's removed state follows the flag. |
  | 10 | 512 | part door | part count u8, byte length u16, count x (part u8, length u16, door save: open u8, locked u8, lock broken u8), 0xFF |
  | 11 | 256 | part window | repeated: part u8 (255 ends), window save (condition i8, open u8) |
  | 12 | 64 | part models | model count u8, count x (part u8, model index u8); the set of shown part models; models absent from the list are hidden. No end marker of its own. oracle V1 (four models 23 to 26 on a new car) |
  | 13 | 8192 | authorization | mode i32 (0 server, 1 local collide, 2 remote collide, 3 local, 4 remote), player online id i16 (-1 none). oracle V1 |
  | 14 | 16384 | passengers | one i16 per seat of the vehicle (the number of seats comes from the vehicle script, not from the packet; the reader takes it from the rest of the body): the online id of the player in the seat, -1 for an empty seat. oracle V1 |

- **VE1.7 Full update, 69 (server to client, reliable ordered, channel 0).** Head (VE1.1), then **the vehicle record** (serialise u8 = 1, class u8 = 33, then the vehicle fields of [vehicles-players](../save/vehicles-players.md) D2 with parts D3,
  in the world save version 251; the record is the same bytes as a vehicle row of vehicles.db), then authorization (mode i32, player i16), the position block (VE1.5) and the passenger list (i16 per seat, to the end of the body).
  Seen: 4,632 bytes (record 4,479) for a SmallCar02 (37 parts), 9,842 bytes (record 9,689) for a SmallCar whose part containers hold loot (39 parts); for a freshly spawned CarNormal 4,497 bytes (record 4,344, 41 parts). The record's length is only known by parsing it; a
  reader finds the trailing blocks from the end (authorization 6, position block 125 for four wheels, then the passengers). All eight captured packets split this way and re-encode byte for byte, and **the record parses and re-encodes identically with the vehicles.db reader** (`tools/save/vehicle.py`, 8 of 8 with the world dictionary of V3): the network record is the saved record, same version 251 form. capture, oracle V1, V3.
- **VE1.8 What the receiver does with a full update.** Unknown id: it builds the vehicle from the record, puts it on its square, registers the id and puts every local player that is not yet in a vehicle into the vehicle they are seated in.
  Known id: it re-reads the record into a scratch vehicle and, only when the vehicle is not under a local driver's control, moves the vehicle to the position of the packet. In both cases it then applies the authorization, stores the position block as
  physics state (when not locally controlled) and applies the passenger list. source only (client behaviour).
- **VE1.9 Remove, 76 (server to client, reliable ordered).** Vehicle id i16. The client removes the vehicle (and, if a local player is in it, moves the player to the vehicle's last position and re-requests it). Layout in [packets-second-set](packets-second-set.md) V2.
  Sent when (a) a 68 with flag 16384 names a vehicle that is not relevant to the sender, (b) a vehicle leaves the world on the server (to every connection that knew it). capture (13 packets), source only for (b).
- **VE1.10 Physics, 71 (reliable, channel 8) and 72 (unreliable, channel 8), both directions.** Vehicle id i16, time i64 (ms), force f32, x y z, quaternion x y z w, velocity x y z, engine speed f32, throttle f32, transmission u8
  (0 reverse, 1 neutral, 2 to 9 gears 1 to 8), wheel count i16, per wheel steering, rotation, skid, suspension length (4 x f32), current speed in km/h f32 (the last field; the server fills it from its own state when it relays).
  Client to server: the driver's client sends its vehicle. Server to client: the relay. 54 bot packets and their relays re-encode byte for byte; the relay is the same bytes (time, position, velocity, wheels unchanged). oracle V1, capture of V1.
- **VE1.11 Towing.** 73 attach (server to client, reliable ordered): vehicle A i16 (the towing vehicle), vehicle B i16 (the towed one), attachment name on A (string), attachment name on B (string); seen `trailer` and `trailer` in two captures.
  74 detach (server to client, reliable ordered): vehicle A i16, vehicle B i16. 75 towing state (server to client, reliable): pair count i32, then count x (towing vehicle i16, towed vehicle i16); 4 bytes when empty. capture (2, 0 and 706 packets).
- **VE1.12 Collide, 77 (client to server, reliable).** Vehicle id i16, player online id i16 (the sender's own player in the stock client), collide bool. The stock client sends it with 1 when its driven vehicle bumps another server-owned vehicle within 16 tiles and with 0
  when one second has passed without a change in the vehicle's simulated state. Effect: VE3.4. Layout accepted by the stock server (V1, V3).
- **VE1.13 Passenger position, 78 (both directions, reliable).** Vehicle id i16, seat i32, position name string (for example `inside`, `outside`). Client to server: a passenger or driver asks to be placed at a named place of the seat; the server checks that
  the seat has an occupant, applies it and relays the packet to every other client, **not back to the sender** (the relay carries the same body). Server to client: the same body. Measured: ann (driver) sent 78 seat 0 `inside`; bob received it, ann received nothing. oracle V3.
- **VE1.14 Passenger request, 79 (client to server, reliable), response, 80 (server to client, reliable).** Request: player slot i32, world chunk x i32, world chunk y i32, loaded stamp i64. The server finds the player's vehicle and, if the vehicle's driver is
  a different player, sends that driver's client a response: vehicle i16, seat i32 (the requester's seat), chunk x i32, chunk y i32, stamp i64. The driver's client answers by telling the requester's map code which chunk to load (a passenger's chunks are loaded
  from the driver's side). Nothing happens when the requester is the driver. Measured: bob (seat 1) sent 79 with chunk (1330, 1175) and stamp 12345; ann (driver) received 80 `vehicle 252, seat 1, chunk 1330, 1175, stamp 12345`, bob received nothing. 79 accepted by the stock server, 80 is genuine server output. oracle V3.
- **VE1.15 Impulse (no packet id in this build).** A vehicle impulse packet exists in the game's code but is not in the packet list of this build ([packet-ids.tsv](packet-ids.tsv) has no entry): nothing sends it.
  source only.
- **VE1.16 Vehicle sound sync, 84 add, 85 remove, 86 update (server to client, reliable, channel 8).** A second, light-weight description of vehicles near a client for the sound system, independent of 70. 84: vehicle id i16, then the full state: script name string, x y z f32, engine state u8
  (as VE1.6), state flags i16, engine speed i16 (rounded down to a hundred), speed km/h i8, gear i8, engine condition i8, engine quality i8, chosen alarm sound string, siren mode i8, minimum wheel skid i8 (percent), steering i8 (percent), road material u8.
  85: vehicle id i16. 86: vehicle id i16, change word u16, then only the fields whose bit is set, in this order: 1 script name, 2 x y z, 4 engine state, 8 state flags, 16 engine speed, 32 speed km/h, 64 gear, 128 engine condition then engine quality, 256 alarm sound,
  512 siren mode, 1024 minimum wheel skid, 2048 steering, 4096 road material. State flag bits: 1 alarm sounding, 2 back-up beeper, 4 battery has charge, 8 door alarm, 16 horn, 32 siren, 64 brake pedal, 128 gas pedal, 256 any tire missing, 512 alarm active.
  A vehicle is sent to a connection only while its sound makes it relevant: radius 500 tiles for an active alarm, a horn or a siren, 150 for the back-up beeper, 50 for a door alarm, 200 for an engine in any state but idle (square distance in x and y); when it stops being relevant a 85 is
  sent. Update packets carry changes only: a driven vehicle produced a 86 with the position bit about every 0.1 s. 108 captured 86 and 2 84 decode and re-encode byte for byte. capture, oracle V1.
- **VE1.17 Helicopter, 88 (server to client, reliable, channel 0).** x f32, y f32, active bool (9 bytes). Sent to **every** connection (no distance test, fully connected or not) on every server step while the event helicopter is flying, and once more with active 0 when it is deactivated. Measured with the server console command `chopper` ("chopper: activated", "Chopper launched"):
  351 packets in 35 s to each bot, gaps 0.081 to 0.112 s (median 0.101 s, 10 per second), the helicopter starting at (11641.9, 10401.9) while the players stood at (10640.5, 9400.5) (about 1,000 tiles away in both axes) and moving (-1.589, -1.589) per packet toward them, i.e. 15.9 tiles per second on each axis; a second `chopper` command stops
  the event. Earlier capture: 51 packets in 1.6 s at the same rate (net-20261108T035446Z-4bc6a6), last one with active 0. The clients play the rotor sound and show the helicopter from the position of the latest packet. capture, oracle V2 (run 20261108T042654Z-7186fe).

### A. Who simulates, authority, correction

- **VE2.1 The server visits the vehicles every 100 ms** (`UpdateLimit` 100 ms). For each fully connected connection and each vehicle inside the connection's relevance square (64 tiles Chebyshev for the stock view range, [replication](replication.md) R1.2) the server keeps a per-connection record: the position and
  orientation it last sent, the authorization it last sent and a pending flag word. The visit sends a 69 when flag 1 is pending (the client asked), else a 70 with the pending flags when the word is not zero. The word is the OR of the flags the vehicle set since the last visit (VE3.1), flag 2 **only** when the client asked
  for it (no vehicle change of the server sets the position flag by itself: none of the 42,626 captured updates has flag 2), flag 8192 when the vehicle's authorization (mode or player) differs from what the connection was told, and flag 16384 once per second for every vehicle (the heartbeat of VE2.3). A vehicle whose physics controller does not exist yet is skipped, and so is a vehicle locked with the Lua method `lockServerUpdate(milliseconds)` (nothing in the shipped game calls it; a mod may). oracle V1 (idle car: only 16384 once per second, 1.00 to 1.01 s gaps; 151 packets per 25 s with 7 vehicles in range), source only for the lock.
- **VE2.2 First contact.** A connection that sees a vehicle for the first time receives a 70 with flags 8192 or 8256 (authorization, plus part models for a vehicle spawned after the connection came), 25 or 32 to 34 bytes, 115 and 84 times in the captures. A client that has no such vehicle replies with 68 flag 1 and gets a 69 at the next visit (within 100 ms). A bot that sends no
  68 never gets a 69 and sees only the updates. capture, oracle V1.
- **VE2.3 Passenger heartbeat.** Once per second the server marks every vehicle with flag 16384; every relevant connection receives a 70 with the seat list. 40,248 of the 42,626 captured vehicle updates are these; per vehicle and connection the gap is 1.00 s (p90 1.003 s). capture.
- **VE2.4 Authority states.** The authorization of a vehicle is one of: server (0, player -1), local (3, the player who drives it), remote (4, what a client calls a vehicle driven by someone else), local collide (1) and remote collide (2). On the wire the server only writes 0, 1 and 3 in
  practice together with the player id (V1: mode 3 player 0; V3: modes 0, 1, 3); a receiver maps "local with my own online id" to its own authority and "local with another id" to remote, and the same for collide (receiver rule, source only). Authority is held by one client at a time.
- **VE2.5 Taking the authority.** When a player enters seat 0 (81) or switches into seat 0 (83) and the engine is running and the vehicle's authorization is still the server's, the server sets authorization local to that player. When the engine is **not** running at that moment the authority stays with
  the server and moves to the driver only when the engine reaches the running state: V1 started the engine with the Lua command `startEngine` at t = 42.1 s (engine states 1 starting at 42.12, 3 start success at 42.22, 5 running at 43.63) and the 70 with authorization local, player 0 followed at 43.72 s, 1.6 s after the start. oracle V1.
  If the vehicle is towing or towed by an unoccupied vehicle the pair is joined by a constraint instead, and both get the driver's authority.
- **VE2.6 Giving the authority back.** When the player in seat 0 exits (82) or leaves seat 0 by a seat switch, the vehicle's authorization returns to the server (0, -1) and, for a towed pair, for both vehicles. The server then stops expecting physics from that client; the vehicle keeps the last position it had (V1: after the driver left, the car stood at the
  driver's last reported position 10649.3, with speed 10.0 still stored and not reset). oracle V1.
- **VE2.7 A client that is not the authority is ignored.** A physics packet is applied only when all of these hold: the vehicle exists, the sender's connection has a player whose online id equals the vehicle's authority player, the packet's time is **larger** than the time of the last applied physics packet of that vehicle, and the
  packet's time differs from the server's clock by **less than 1000 ms**. Otherwise it is dropped without a reply, a counter or a log line. Measured: 54 consecutive packets 150 ms apart from the authorized driver all applied (server x followed the packets exactly: 10649.3 after the last); one packet with a time 5 s in the past and one from the
  other player (seated in seat 1) were not applied (vehicle position unchanged, nothing relayed). oracle V1. A packet from the authority that the speed check refuses is not applied either: an 80-tile jump in one 72 (1.1 s after the previous sample) logged `speed=72.58 > limit=70.0` for the Speed family (the reason text is prefixed with the packet's internal name) (counter 1 of 4, the limit being the SpeedLimit server option; the other Speed family limits are in [anti-cheat](anti-cheat.md) S1) and the vehicle stayed where it was. oracle V3.
  **A physics packet from a sender that is not the authority is not applied, but the speed field in its last four bytes is** (V3: the driver sat in seat 0 with the engine off, the server owned the vehicle; its 72 left x unchanged and the vehicle's `getCurrentSpeedKmHour` read the packet's 5.0; no relay was sent). Any client can therefore set the reported speed of any vehicle it knows (question mp.vehicles.005). oracle V3.
  The server's clock is the nanosecond clock returned in the time-sync reply (packet 100, server time in ns divided by one million, [packets-first-set](packets-first-set.md) P2.7).
- **VE2.8 What the server does with an accepted physics packet.** It copies position, orientation, velocity, engine speed, throttle, transmission and wheel states into the vehicle, remembers the packet time and **relays the packet unchanged to every other fully connected connection for which the new position is relevant**, in the same form it arrived (reliable or unreliable);
  the sender gets no echo. Relay delay measured 2.4 to 12.5 ms (median 10.4 ms) on loopback; the relay of 71 and 72 kept the order. The server's own 70 position block (flag 2) is never sent for this (VE2.1): bob received 78 vehicle updates and none had the position flag while 40 72s and 14 71s arrived. oracle V1.
- **VE2.9 Physics send rates of the driver's client.** The stock client sends a physics packet when it is the authority: first at most every **300 ms**; after a send in which the vehicle had moved more than 0.03 tile since the previous send the period is set to **150 ms**; after a send in which it had not moved the period eases back toward 300 ms
  (each send moves the period by one tenth of the way to 300 ms). The packet goes as 71 (reliable) when a 500 ms timer says so and as 72 (unreliable) otherwise, so about one in three to four packets is reliable while moving. A towed vehicle sends nothing: the towing vehicle's packet covers it. source only (the stock client was not available to measure; bot packets used 150 ms and every fourth reliable and were all applied).
- **VE2.10 Receiver interpolation (client side, not observable with bots).** A client renders a vehicle it does not drive from a history of position blocks with a **delay of 500 ms** (history kept 800 ms), interpolating positions, velocities and wheel values linearly and the orientation by normalised linear interpolation; with a ping above 290 ms the delay grows toward 1500 ms (three times)
  and shrinks back slowly; a vehicle that has stopped receiving data is held at the last block. Two remote vehicles closer than 10 tiles to each other are simulated by the receiver's physics instead (so collisions between two remote cars look right). Every second a client compares its physics copy of a vehicle with the update and asks the server for a position block (68 flag 2)
  when x or y differs by more than 0.05 tile. source only.

### E. Entering, leaving, seats, collision, towing

- **VE3.0 The three seat packets 81, 82, 83** have the layout of [packets-second-set](packets-second-set.md) V1 (vehicle i16, player i16, seat i32; switch seat: seat from i32, seat to i32 after the player). Client to server the player field is the sender's local slot (0); server to client it is the online id.
  **The server relays every accepted 81, 82 and 83 to every fully connected connection, the sender included** (no distance test): in V1 both bots received the relay of 81, 82 and 83, with the sender's copy arriving first within the same visit. oracle V1. After an exit the server also sends the equip packet (19) of the exiting player to the clients near it.
- **VE3.1 Enter.** The server rejects an enter when the player is farther than 7.0 tiles from the seat's outside position ([anti-cheat](anti-cheat.md) V1), when the vehicle or player is unknown, or when the seat is occupied by another player. A rejected enter is answered to the sender **only** with an **82 (exit)** carrying the seat that was asked for, which makes the client undo its optimistic seating (V1: ann's enter from 9.3 tiles produced one extra 82 to ann and nothing to bob; ann received four 82, bob three, for three accepted exits).
  An accepted enter puts the player in the seat, then applies VE2.5 (authority). The seat also needs a seat part with an item installed (a vehicle without its seat cannot be entered); source only for that last condition. oracle V1 (accepted at 3 tiles), anti-cheat V1.
- **VE3.2 Exit** is accepted without checks; for seat 0 the authority returns to the server (VE2.6) and the exiting player's equipment is re-announced (19). oracle V1.
- **VE3.3 Switch seat.** The server takes the new seat for the player (refused when another player sits there), applies VE2.5 when the new seat is 0 and VE2.6 when the old seat was 0, and relays. The reply to a refused switch is a 83 with the two seats swapped (seat to, seat from). V1: bob in seat 1 sent 83 (0 to 1) with the vehicle empty of other players: the driver became bob. oracle V1, source only for the refusal reply.
- **VE3.4 Collide, 77** (VE1.12). The server sets the authorization of the vehicle (and of the vehicle it tows or is towed by) to **local collide** with the player id **named in the packet** when the collide flag is 1, and when it is 0 to **local** with that player id (or **server** when the id is -1); it ignores the notice when the vehicle's authorization is already plain local.
  Nothing is checked about the sender or the player id: V1 accepted a 77 for a parked car that nobody drove, from a player who sat in no vehicle, and the next full update told the requester authorization 1 (local collide) with player 0. A 77 for a vehicle whose authorization is already plain local (the driver's own, V3: collide 1 then 0 from the driver) changes nothing and produces no packet. The client side meaning: a driver's client that finds its vehicle in contact with a server-owned vehicle closer than 16 tiles reports the contact so that the other vehicle is simulated by the driver's client too
  (to avoid two simulations of a crash); a second without any change in the contact state ends it. oracle V1 (accepted), source only (client behaviour).
- **VE3.5 Towing.** Attach and detach are made by the Lua commands `attachTrailer` and `detachTrailer` of the `vehicle` module (section C): the server joins the two vehicles with a point constraint at the named attachments (script attachment names such as `trailer` and `trailerfront`), records the pair (towing vehicle id to towed vehicle id) in its towing table
  and sends the table change to **all** connections as 73 (attach) or 74 (detach). Every new connection receives the whole table in 75 at login ([replication](replication.md) R4.3: 704 packets in the captures). The towed vehicle gets the towing vehicle's authority; the physics packets of the towing vehicle carry the movement of both, the towed vehicle is moved by
  the receiver's constraint. A constraint that breaks (a hard impact, the hitch out of reach) makes the driver's client send `detachTrailerSpontaneous`. Measured (V3, the car 252 and the trailer 251, `attachTrailer` with attachments `trailer` and `trailer` sent by ann standing next to them): 73 reached both bots at once, followed 0.1 s later by a 70 with flag 8192 giving **authorization 1 (local collide) and player 0 (the player who attached)** for the car, although nobody sat in it, and a sound update 86; `detachTrailer` produced 74 to both and no authorization packet; the trailer's own towing state was read back with the Lua method `getVehicleTowing`. Attachment name pairs tried in V2 (`trailer` with `trailerfront`) joined nothing (no 73). A late joiner (V3, bot cyd) received 75 once at entry together with the 70 and 84 packets. oracle V2, V3, source only (constraint behaviour).
- **VE3.6 Vehicle removal on the server** (a burnt wreck taken away, `vehicle.remove`, a chunk reset): occupants are removed with an **exit vehicle** object change (character change 33 of [sync-world-objects](sync-world-objects.md) O8, target kind 1) and the vehicle is dropped; every connection that knew it receives 76. source only.

### C. The `vehicle` command module (Lua channel 198)

Client commands are the `sendClientCommand(player, 'vehicle', command, args)` of the shipped Lua (and of the game's own code, marked J) carried in the Lua client-command packet ([sync-world-objects](sync-world-objects.md), packet 198, `args` a network-form table E4.2); the server's `OnClientCommand`
handler of the shipped Lua (`server/Vehicles/VehicleCommands.lua`) runs the command with the sender's player. There is **no server-to-client command in module `vehicle`**: results reach clients as vehicle updates (flags in the last column). A command that needs the sender's vehicle does nothing when the sender sits in none (a debug line only);
`veh` below means `args.vehicle`, the vehicle id (the `getId()` of the vehicle). Capability = the role capability the server checks (`checkPermissions`); a player without it gets no reply and no state change.

| Command | Args | Sent by | Server effect | Capability | Flag set |
|---|---|---|---|---|---|
| startEngine | none | J (start action, key in hand or hotwired) | the driver's engine start with `haveKey` = the sender's inventory holds the vehicle's key; the engine goes through states 1, 3, 5 | none | 4 (several), 8 |
| setHeadlightsOn | on | UI | headlights of the sender's vehicle | none | 8 |
| setStoplightsOn | on | J (brakes) | stop lights | none | 8 |
| onHorn | state "start" or "stop" | UI, J | horn on or off | none | 1024 |
| onBackSignal | state | J (reverse gear) | back-up beeper | none | 1024 |
| setLightbarLightsMode, setLightbarSirenMode | mode (0 off; limited to 0 when the light bar part has condition 0); siren also records the siren start time | UI | light bar | none | 1024 |
| toggleHeater | on, temp | UI | heater part mod data active and temperature | none | 16 |
| setTrunkLocked | locked | UI (commented out in the 42.22 menu) | trunk lock | none | 512 |
| putKeyInIgnition | key (item), container (id) | J | key into ignition (driver only) | none | 4096 |
| removeKeyFromIgnition | none | J | key out (driver only) | none | 4096 |
| putKeyOnDoor, removeKeyFromDoor | veh, key | UI | key left in the door | none | 4096 |
| damageWindow | veh, part, amount | J | damages the window of a part | none | 256, 2048 |
| crash | veh, amount, front | J (collision) | the driver's client reports a crash; the server applies the damage to the vehicle (driver only) | none | 2048 and others |
| damageObjects | veh, damage | J | damage to the objects hit by the vehicle (driver only) | none | |
| damageFromHitChr | veh, dmgFront, dmgBack | J | damage from running over a character (driver only) | none | 2048 |
| configHeadlight | veh, part, dir (1 up, else down) | UI timed action | headlight focus | none | 8 |
| setBloodIntensity | veh, id (Front, Rear, Left, Right), intensity | UI | blood on the body | none | 4096 |
| setHSV | veh, h, s, v | UI | paint colour; transmitted at once | none | 4096 |
| setSkinIndex | veh, index | UI | skin | none | 4096 |
| attachTrailer | vehicleA, vehicleB, attachmentA, attachmentB | UI timed action | joins; VE3.5 | none | 73 to all |
| detachTrailer, detachTrailerSpontaneous | veh | UI, J | breaks the joint | none | 74 to all |
| getKey | veh | debug UI | creates the vehicle's key in the sender's inventory and announces it | UseMechanicsCheat | |
| repair, repairPart | veh (, part) | debug UI, J (repair after a crash, other player's) | full repair | UseMechanicsCheat | 2048 and others |
| setPartCondition | veh, part, condition | debug UI | sets a part's condition and recomputes the item stats | UseMechanicsCheat | 2048 |
| setContainerContentAmount | veh, part, amount | debug UI, refuel from a pump | sets a container part's content (gas tank) | UseMechanicsCheat | 16 |
| setRust | veh, rust | debug UI | rust | UseMechanicsCheat | 4096 |
| setAlarmed | veh, alarmed | debug UI | alarm armed | UseMechanicsCheat | 4096 |
| cheatHotwire | veh, hotwired, broken | debug UI | hotwire flags | UseMechanicsCheat | 4096 |
| remove | veh | debug UI, J (dismantle) | removes the vehicle for good (VE3.6); the server drops the command **before the Lua handler** unless it runs in debug mode, the role has GeneralCheats, or the sender's character is allowed to dismantle | UseMechanicsCheat | 76 |

Table source: the handler file (all 33 handlers) and every `sendClientCommand` call of the shipped Lua; the game-side senders from the class E read. The flags column is source-derived except where V3 measured it (section M, VE7.1).

### T. Actions that run on the server (timed actions) and what they transmit

Installing and uninstalling parts, opening and closing doors and windows, locking doors, smashing windows, filling and emptying fuel, starting, stopping and hotwiring engines, repairing the engine and the light bar, washing, tire inflation and deflation, taking engine parts and removing burnt wrecks are timed actions
of `shared/Vehicles/TimedActions` that the client announces with the net timed action packet 122 ([sync-items](sync-items.md) K14 to K18) and the **server completes**. They change the server's vehicle and call one of the transmit functions, which sets the matching flag of VE1.4 for the part (the flag word is cleared after each visit, VE2.1):
`transmitPartItem` (128), `transmitPartCondition` (2048), `transmitPartModData` (16), `transmitPartUsedDelta` (32), `transmitPartDoor` (512), `transmitPartWindow` (256), `transmitPartLight` (8), `transmitEngine` (4), `transmitRust`, `transmitColorHSV`, `transmitSkinIndex`, `transmitAlarmed` (4096). A part is listed in a section
only when it was flagged since the last visit; the flags of all parts are cleared after the visit. A part item section also carries the result of an install: the item save of the new part item. After a successful or failed install/uninstall the server tells the acting player's client with the object change **mechanicActionDone** (character change 32, one bool, success) which
raises the Lua event `OnMechanicActionDone`. Starting an engine with no key makes the server send the object change **vehicleNoKey** (character change 35, no data) to the driver; the client then shows the no-key icon above the player.

### H. Vehicle hits on characters (164 zombie, 165 player, 166 animal)

- **VE5.1 Layouts** (client to server, reliable ordered, channel 0; the server relays accepted hits to the other connections): 164: the driver as an attacker body ([packets-second-set](packets-second-set.md) C2: character reference, state flags, three reaction strings, player flags, charge, aiming level, combat speed, attack type, attack variables, hit list), vehicle id i16, target zombie head
  (C2 zombie head), vehicle damage (force f32, direction x f32, direction y f32, head hit u8, hit legs bool, ignore damage bool, remove knife bool, damage f32 = the 20-byte hit record of C2, then three bools: target hit from behind, target staggered back, target knocked down), fall (x f32, y f32, z i8, direction f32). 165: the same with the victim as an attacker body
  instead of the zombie head. 166: attacker body, vehicle id i16, animal id i16, vehicle damage (no fall). Built from the genuine C2 sub-formats; the 164 and 165 forms were built by the bots (V3: both refused by the stock server's checks, see VE5.3).
- **VE5.2 Who sends.** The driver's client sends one hit per character struck; the client of the struck player does not send anything (damage to a player by a vehicle is decided from the driver's report and the server's own formula). A struck character plays the hit reaction after a 500 ms hold on the receiving client (the vehicle hit is postponed
  500 ms so that the character is in the place the server has). source only.
- **VE5.3 What the server checks.** The sender must own the player named as the attacker, the vehicle must exist and have a driver that is one of the sender's players (a hit sent by a passenger or a stranger is rejected with the reason "driver is not authorized"), the target must be within **10 tiles** of the attacker
  (short-distance check, [anti-cheat](anti-cheat.md) H5), and for a player victim the safety/PVP rules of H7 apply. A rejection counts toward the matching anti-cheat counters and drops the hit. Measured (V3, the driver ann in seat 0 of a hotwired car, zombie and player targets, debug server): the zombie hit was rejected by the short-distance check (`distance=10.31 > range=10`, counter 1 of 2), the player hit was rejected by the safety family (`pvp is disabled by players`, counter 1 of 1, both safeties on) for ann and for bob alike, the victim's health stayed 100.0 and nothing was relayed. The accepted path (target inside 10 tiles, safety off) and the driver check were not reached; the order of the checks (short distance, safety, vehicle) is the order of the packet's declaration. oracle V3, source only for the rest.
- **VE5.4 What the server does.** Zombie: the hit force and direction are stored, the zombie takes the vehicle-impact damage computed by the server from the vehicle's **impact velocity** (not from the packet's damage field), is flagged knocked down and staggered as the packet says, and the driver is added to its aggro. Player victim: the same damage rule, flagged knocked down
  as the packet says; the pvp log records "vehicle" with the damage. Animal: the animal's health is set to 0 (always dies). The accepted hit is relayed to the other connections, which play the reaction (for a player victim the "washit" reaction is raised on the victim's client). source only for the formula; V3 reached only the refusals (VE5.3).
- **VE5.5 Vehicle hits and the fall**: the fall block (x, y, z, direction) is the place and facing in which the hit character should end after the reaction; a block with x or y equal to 0 is ignored. source only.

### K. Keys, locks and ownership

The server keeps these per vehicle: the key id (an integer chosen at spawn, stored in the vehicle record as "key id"), whether a key is in the ignition or in a door (`properties` section, VE1.6), the hotwire flags, the door lock state of every door part (`part door` section: open, locked, lock broken) and the trunk lock. The key item (`Base.CarKey`, with the key id in its data) is an ordinary inventory item: only the holder of an item with the vehicle's key id can start the engine without hotwiring.
Doors and trunk lock/unlock are part-door changes made by the server's timed actions (VE-T); the client never sets them directly. There is **no owner** of a vehicle in the protocol: any player can enter an unlocked vehicle, nobody is recorded as its owner, and the vehicle row of vehicles.db has no owner field ([vehicles-players](../save/vehicles-players.md) D1). The "owner" feature of a mod is Lua mod data on the vehicle,
which is part of the vehicle record (mod data of the record, D2) and so reaches clients only in a full update.

### S. Spawning and late joiners

- **VE6.1 Spawn.** Vehicles are created by the server only: when a chunk is first generated or loaded (vehicle zones and the saved vehicles of that chunk, vehicles.db), by the Lua functions `addVehicleDebug` and `addVehicle`, by the admin command of the debug menu and by randomized vehicle stories. The id is assigned **when the vehicle is first visited by the send loop** (the `getId()` of a new vehicle is -1 until then):
  ids come from a pool of 16-bit values counted down from 255 first (ids 245 to 255 in a fresh world, 250 and 249 for the two vehicles spawned by the probes), the pool grows by 256 when needed, the maximum is 32,767. A new vehicle is not announced by a packet of its own: each connection finds out through the first 70 (VE2.2).
  The vehicle is stored in vehicles.db with the chunk it stands in and written again when its chunk saves or a player enters or leaves it ([server-persistence](server-persistence.md)).
- **VE6.2 A late joiner** gets, in its first seconds: 75 (towing table), then for each vehicle in the relevance square a 70 with flags 8192 or 8256, then (after its own 68 flag 1) the 69. Vehicles are therefore complete about 100 ms after the client's request. [replication](replication.md) R4.3 lists the counts (8 vehicle updates in the measured join).
- **VE6.3 Vehicles outside every player's relevance square are not simulated**: a vehicle whose chunk is not loaded does not exist on the server (it is in the database); a vehicle with chunks unloaded around it (any of the nine chunks around it not loaded) has its physics switched off. source only.

### M. Measured results (run V3 = 20261108T043608Z-1713f4 unless said otherwise)

- **VE7.1 Flags caused by the `vehicle` commands and by server-side changes** (what the second bot received for the car in the 2 s after each; a heartbeat 16384 that fell in the window is left out). Headlights on/off: 8 (lights). Stop lights: 8. Horn start: 1024 (sounds) and a sound add 84; horn stop: 1024 and a sound remove 85. Back-up signal start/stop: 1024 and 84/85.
  Light bar lights mode: 1024; siren mode: 1024. Trunk lock: 512 (the trunk door part: **the trunk lock is the door lock of the trunk part**). Heater toggle: 16 (part mod data of the heater part). Blood intensity, paint colour (HSV), skin index: 4096 (properties). Window damage: 128 + 256 (part item and window). Crash (20 points, front): 2048 + 256 (part condition and window).
  `startEngine` (hotwired car, driver in seat 0): 4 twice (starting, start success), then 8196 = engine (running) + authorization (VE2.5), a part mod data 16 and sound packets 84, 86. Server-side changes made with the transmit functions of section T: door open 512; door lock 512; window open 256; part item removed 128 (+ 2048 condition); part condition 2048; part mod data 16 (a gas tank amount). 
  Commands with **no visible effect for the plain player** because they need UseMechanicsCheat: setRust, setAlarmed, repairPart, setPartCondition, getKey, repair, cheatHotwire, setContainerContentAmount (no flags and no packets). `damageObjects` and `configHeadlight` set no flag (the headlight focus is not transmitted). putKeyOnDoor/removeKeyFromDoor with a plain number as the key did nothing.
- **VE7.2 Relevance of vehicle updates.** The car stood still while the second bot's reported position moved along the x axis (one 6.5 s window each): 40 tiles: 8 updates; 56: 7; 60: 8; 63: 8; **64: 9; 65: 0**; 66, 70, 90: 0. The boundary is the relevance square of [replication](replication.md) R1.2: updates reach a client while |dx| and |dy| are at most 64 tiles; a heartbeat per second is the only update of a standing vehicle, so 6 to 9 packets per window. A 68 with flag 16384 from 90 tiles away produced one 76 at once and then no more updates (the client forgets the vehicle).
- **VE7.3 Enter and exit** with the engine off: the server kept the authority (the seated driver's physics packet was not applied) and the next heartbeat showed the player in seat 0. Engine start moved it as in VE2.5. After the exit the vehicle kept speed 12.0 and engine running in the server's state (no reset). Authority stayed with the player who attached a trailer until the next change (VE3.5).
- **VE7.4 Eat body (97)** with zombie id, target kind 0 and then kind 2: the packet came back unchanged to both bots, **the sender included** (4 packets for 2 sends). The zombie was a server-owned zombie with no client simulating it. oracle V3.
- **VE7.5 Helicopter (88)**: VE1.17. **Late joiner**: VE6.2 (V3: the third bot got 70 x36, 75, 84, 87 in 4 s).

## Ranges and edge cases

- A vehicle id is an i16 from 0 up to 32,767 (the pool starts at 256 ids and grows by 256 when needed); -1 is "no vehicle" in every packet; a vehicle with no id yet (a new spawn, before the first visit of the send loop) cannot be addressed by a client command.
- A vehicle with zero seats (a trailer, a burnt wreck) has an empty passenger list: its heartbeat 70 is 19 bytes (flags 16384, length 0, end marker) and its updates with flags 16384 and other sections end with an empty list. capture (flags 28736 and 24576/24640 with 0 passengers).
- A part index in a section that the receiver's script has no part for: the entry is skipped by its length (door, mod data) or, where a section has no length per entry (item, window, models), the receiver reads on with a wrong state; senders and receivers run the same script so this does not occur between stock builds. A mod that changes a vehicle script on one side only breaks these sections.
- A light count that differs between sender and receiver makes the receiver ask for a full update (68 flag 1) and skip the section.
- The 70 length field (u16) caps a section list at 65,535 bytes; the largest captured update is 1,795 bytes; the largest full update 9,842 bytes.
- Several seats, one driver: only seat 0 gives the authority; a passenger's client sends nothing about the vehicle except 78 and 79.
- A vehicle that is driven and towing a trailer: one physics packet per step for the pair; the trailer's own authorization equals the tow vehicle's.
- Server restart: vehicles come back from vehicles.db with authorization server and no passengers (players inside are placed by the player blob's vehicle block, [vehicles-players](../save/vehicles-players.md) D14).
- A vehicle that leaves every player's relevance square keeps its last state on the server; clients drop it on the next 16384 request (VE1.3). While nobody is near, a vehicle whose chunks unload is saved and removed from the world.

## Randomness

None at the wire level. Server-side choices that appear in vehicle packets: the key id and colour at spawn, the part conditions at spawn, the alarm sound (`VehicleAlarmE` in V1) and the engine quality/loudness/power of the new vehicle; they are the vehicle script's random draws (vehicle zones, [vehicles-players](../save/vehicles-players.md)).

## Lua-visible API

`getVehicleById(id)`, `addVehicleDebug(script, direction, skin, square)`, `addVehicle`, `BaseVehicle` methods used by the shipped Lua: `getId`, `getX`, `getY`, `getZ`, `getScriptName`, `getKeyId`, `getDriver`, `isDriver`, `isEngineRunning`, `isEngineWorking`, `tryStartEngine`, `getCurrentSpeedKmHour`, `getPartById`, `getPartByIndex`, `getPartCount`, `transmitPartItem`, `transmitPartCondition`,
`transmitPartModData`, `transmitPartUsedDelta`, `transmitPartDoor`, `transmitPartWindow`, `transmitPartLight`, `transmitEngine`, `transmitRust`, `transmitColorHSV`, `transmitSkinIndex`, `transmitAlarmed`, `transmitBlood`, `transmitCharacterPosition`, `setHeadlightsOn`, `setStoplightsOn`, `onHornStart`, `onHornStop`, `onBackMoveSignalStart`, `onBackMoveSignalStop`, `setLightbarLightsMode`, `setLightbarSirenMode`,
`putKeyInIgnition`, `removeKeyFromIgnition`, `putKeyOnDoor`, `removeKeyFromDoor`, `createVehicleKey`, `cheatHotwire`, `repair`, `permanentlyRemove`, `addPointConstraint`, `breakConstraint`, `getVehicleTowing`, `getVehicleTowedBy`, `lockServerUpdate`, `setColorHSV`, `setSkinIndex`, `setAlarmed`, `setRust`, `setBloodIntensity`, `crash`, `damageObjects`, `damageFromHitChr`;
`VehiclePart` methods `getDoor`, `getWindow`, `getInventoryItem`, `setInventoryItem`, `getCondition`, `setCondition`, `getContainerContentAmount`, `setContainerContentAmount`, `getModData`; `sendClientCommand(player, 'vehicle', ...)`; `checkPermissions(player, Capability.UseMechanicsCheat)`; `sendObjectChange` for the character changes of section T. Events: `OnEnterVehicle`, `OnExitVehicle`, `OnContainerUpdate`, `OnMechanicActionDone`, `OnClientCommand`.

## Harness

`python3 tools/oracle/mp_vehicles_run.py PHASE...` (phases `explore drive commands tow` of the first run; `setup cmds drive2 tow2 range hits chopper animals corpses` of the later runs; each phase writes events to `.local/golden/multiplayer/vehicles/<run id>.jsonl`, the packets the bots received to `<run id>.taps.jsonl` and the packets they sent to `<run id>.sent.jsonl`; the capture of the run is `.local/captures/net-<run id>`),
`python3 tools/oracle/mp_cap_samples.py OUT TYPES` (all genuine packets of the chosen types from the recorded captures), `python3 tests/oracle/multiplayer/vehicles/check_vehicles.py` (decode and re-encode of 42,626 genuine updates and all other vehicle packets; exit code 1 on a difference). Codecs: `tools/protocol/mp_codecs/vehicles.py`.

## Not specified (open)

- The stock client's physics send rates and the receiver's interpolation numbers: source only, not observable with bots (question mp.vehicles.001).
- The vehicle record's part-by-part item contents beyond [vehicles-players](../save/vehicles-players.md) D2 and D3 (checked on 7 genuine full updates and the world's vehicles.db rows, not on a vehicle carrying animals or a towed trailer).
- The exact damage numbers a vehicle hit does to zombies and players (depends on the impact speed of the physics engine; the engine's contact model is the physics spec's).
- The key ring, hotwire skill roll and alarm trigger rules (server-side vehicle behaviour, not wire format): the vehicle behaviour rows of the ledger (spec/ledger).
- A vehicle impulse packet exists in the code but not in the packet list of this build (VE1.15).
