# Items and actions on the wire: transactions, containers, floor items, item fields, timed actions

Ledger ids: net.packet.120.item_transaction, net.packet.121.general_action, net.packet.122.net_timed_action, net.packet.123.build_action,
net.packet.124.fishing_action, net.packet.125 to 143 (see the table in K0), net.packet.149 to 151, net.packet.300, mp.items.001 to mp.items.040
Tier: exact for layouts, structural for rules, statistical for none
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence. Layouts and rules marked **oracle** were reproduced by the run 20261108T041514Z-5f620f (script `tools/oracle/mp_objects_run.py`, golden output
`.local/golden/multiplayer/objects/`, a scratch stock server with three bots) or by the earlier runs of
[anti-cheat](anti-cheat.md) section T and [packets-second-set](packets-second-set.md). Layouts marked **capture** were decoded from the stock-client
capture `cap12` or the bot captures (`.local/captures/`). Everything marked **source only** was read from the decompiled game (class E) and was not
seen on the wire; the provenance entry (`spec/PROVENANCE.md`, "spec/protocol/sync-items.md") lists the paths read and the question each answered.
Primitive types, strings, tables: [game-packet-envelope](game-packet-envelope.md) E2 to E4. Who is "relevant" to a position, how the server
filters recipients, and the ordering channels: [simulation-ownership](simulation-ownership.md) and the replication spec of the coordinator
(`spec/protocol/replication.md`, if present). World objects (doors, windows, barricades, generators, fires, plants, zones, chunk state) are in
[sync-world-objects](sync-world-objects.md). The item bytes themselves: [item-records](../save/item-records.md).

## Behaviour

The server owns every item. A client never creates, moves or deletes an item by itself: it asks, the server checks, and the server tells everyone
near the item what happened. Four request styles exist.

1. **Item transactions (120).** A move of items between two containers (a player's inventory, a bag, a world container, the floor, a corpse, a
   vehicle part). The client asks (state request), the server answers at once (accept with a duration, or reject), waits that duration, performs
   the move itself, and sends the final state (done). Other players learn about the move from container update packets (125, 126, 129, 132), not
   from the transaction.
2. **Timed actions (121 to 124).** The shipped Lua timed actions (eat, craft, build, fish, open a door, fuel a generator, ...) are run on the
   server as well. The client announces an action by its Lua class name and constructor arguments (122), the server builds the same action in its
   own Lua, answers with a duration, runs the action's server hooks and, when the time is over, calls its `complete` function, which changes the
   world. 123 does the same for building, 124 for fishing, 121 cancels.
3. **Server pushes.** Lua running on the server (inside an action or an event) changes an item or a container and calls the Lua functions that
   send the change to the clients: `sendAddItemToContainer`, `sendRemoveItemFromContainer`, `sendReplaceItemInContainer`, `syncItemFields`,
   `sendItemStats`, `syncItemActivated`, `syncItemModData`, `syncHandWeaponFields`. Packets 125 to 128, 136, 143, 149 to 151 carry them.
4. **Client reports.** A few facts only the owner knows are reported by a client and relayed by the server: an item switched on (143), an alarm clock
   changed (140, 141), a floor item rotated or offset (142), item fields changed (149), item mod data (150 is server to client only).

## Rules

### K0 Packet table

Direction: c = client to server, s = server to client. "Cap" is the capability the sender's role needs; a sender without it is treated as in
[anti-cheat](anti-cheat.md) K (capability violation). `Login` means the basic login capability every role has. Reliability and channel are those of
`packet-ids.tsv`. "Handled by" is the table's S/C/SC column.

| Id | Name | Handled | Cap | Delivered to | Section |
|---|---|---|---|---|---|
| 120 | item transaction | SC | Login | s: the requester only | K5 to K12 |
| 121 | general action | S | Login | c only | K13 |
| 122 | net timed action | SC | Login | s: the requester only | K14 to K16 |
| 123 | build action | SC | Login | s: the requester only | K19 |
| 124 | fishing action | SC | Login | s: the requester only | K20 |
| 125 | add items to container | C | Login | s: the owner (inventory) or every client relevant to the container | K21 |
| 126 | remove items from container | SC | EditItem | s: as 125; c: relayed to the others | K22 |
| 127 | replace item in container | C | Login | s: as 125 | K23 |
| 128 | sync item delete | SC | EditItem | same as 126 | K22 |
| 129 | add item to map | C | Login | s: relevant clients | K25 |
| 130 | add object to map | SC | AddItem | c: server creates the object, relays to relevant clients | K26 |
| 131 | add corpse to map | SC | Login | s: relevant clients | K27 |
| 132 | remove item from square | C | Login | s: relevant clients | K28 |
| 133 | remove corpse from map | SC | Login (plus K27 permission) | s: relevant clients | K27 |
| 134 | request items for container | S | Login | c only | K24 |
| 135 | remove contested items from inventory | C | Login | s: the sender of the failed removal | K22 |
| 136 | item stats | SC | Login | s: relevant clients (see K30) | K30 |
| 137 | add broken glass | SC | Login | s: relevant clients | K36 |
| 138 | add explosive trap | C | Login | s: every client | K37 |
| 139 | sledgehammer destroy | SC | UseDebugContextMenu | s: relevant clients | K38 |
| 140 | sync player alarm clock | SC | Login | relevant clients (includes the sender) | K33 |
| 141 | sync world alarm clock | SC | Login | relevant clients (includes the sender) | K33 |
| 142 | sync extended placement | SC | Login | relevant clients except the sender | K34 |
| 143 | sync item activated | SC | Login | relevant clients (includes the sender) | K32 |
| 149 | sync item fields | SC | Login | see K31 | K31 |
| 150 | sync item mod data | C | Login | relevant clients | K35 |
| 151 | sync hand weapon fields | C | Login | the owner | K35 |
| 300 | send item list net | SC | Login | the named receiver, or everyone | K39 |

Notes. Ids 125, 127, 129, 132, 135, 138, 150, 151 are handled only by the client: a client that sends them is ignored (**source only**: the
handled-by column; **oracle**: the packet was never sent by a bot because no stock client sends it). Ids 134, 121 are handled only by the server.
Channel 1 (items) carries 120 to 129, 132, 143 and 149 to 151; channel 0 carries 131, 133 to 142 and 300 (`packet-ids.tsv`).

### K1 Shared field formats

All numbers big endian (envelope E2).

**K1.1 Player reference.** i16. Client to server: the sender's local player slot (0 to 3; -1 appears when the sender names no player). Server to client: the player's online id. A server that cannot resolve a slot to a player drops the packet
(**source only**). A reference to a slot of another connection cannot be written, which is why an item of another player is never found by a client
request (anti-cheat T2).
**K1.2 Container reference.** Exactly the table I1 of [packets-second-set](packets-second-set.md): type u8 (0 undefined, 1 dead body, 2 world item, 3 object
without container, 4 object container, 5 container in a vehicle part, 6 vehicle part, 7 player inventory, 8 bag in an inventory, 9 floor) then the
fields of that type. This spec adds meaning. The coordinates are tile coordinates: x i32, y i32, z i8. "Object index" is the position of the object in
the tile's object list (the same index the object has in the chunk save and in 197/199/200); "container index" is the position in the object's
list of containers (0 for the main one). Type 9 (floor) carries a u8 count and that many (x i32, y i32) extra squares: the container is the union of
the floor items of the named square and of those squares; count 0 (the usual) means just the named square; a client that opens a pile of several
squares lists them all (but see the quirk below). Type 2 names a floor item by its item id and works for a bag lying on the floor. Type 8 names a bag by its item id and works
at any depth of nesting (the receiver searches the inventory recursively). Type 7 and 8 need a resolvable player (K1.1). **Quirk**: a floor reference with exactly one extra square is written with a count of 0, so the extra square is lost; with two or more extra squares all are written. Observed: types 4 (cap12,
216 packets), 7, 8, 9, 2 (bot runs). A reference whose square is not loaded, or whose index is out of range, resolves to "no container": the packet
is dropped (**source only** for the server; the client of the same build delays the packet until the square arrives, K40).
**K1.3 Unsized item body (a "player item").** bool present, then if set the item bytes of I4 to I12 of [item-records](../save/item-records.md) with no length
prefix: registry id i16, save type i8, item id i32, header and the kind extras. Used by 127 (and the weapon parts inside 151).
**K1.4 Sized item.** i32 length then the same bytes: used by 138, 124 (fish), the Lua table value type 4 of E4.2 (the receiver reads it as a sized item
and returns nothing for a length it cannot parse), 139's reply none. An unknown registry id skips the body by the length.
**K1.5 Item list (a "compressed" list).** u16 group count then the groups of I2 (count n, a sized item, n-1 extra ids). Used by 125, 300 and the
equipped-item form of 19 (u16 1, i32 1, one sized item). I14 of item-records gives the packet-level forms. The sender groups items of one registry id
that are byte-equal apart from the id; the receiver must accept any grouping.
**K1.6 Bit header.** A flags word that is written before the fields it describes but filled in after them: the reader sees the word first, then the
fields whose bit is set, in the order of the bits from low to high. The word is 1, 2, 4 or 8 bytes big endian depending on the packet (136 uses 4).
**K1.7 Square reference.** Three f32 (x, y, z): a tile in tile units, the receiver takes the integer part. (Used by 130, 204, 203.)

### K5 Item transaction (120): layout

The layout is I2 of [packets-second-set](packets-second-set.md): id u8, state u8 (0 reject, 1 request, 2 accept, 3 done), and unless the state is reject:
player (K1.1), entry count i32, per entry item id i32 (-1 when the entry names a floor item or a corpse by its container) + source container (K1.2) +
destination container (K1.2), flags u8, then by flag: 1 an extra string, 2 a direction u8 (0 N, 1 NE, 2 E, 3 SE, 4 S, 5 SW, 6 W, 7 NW, 8 unused order of the
Lua direction list; the values seen in bot requests were not used), 4 a duration i64 in milliseconds, 8 three f32 (x, y, z offset of the drop).
Client to server the flags 4 is clear; server to client it is always set (**source only**; 15 of 15 server packets in the captures carry a duration).
The client's `id` is a counter that starts at 1, skips 0 and wraps at 255 (**source only**); 0 means "no transaction" in the Lua API.
The extra string is the name of an item type: the "extra option" of a worn item (the Lua menu entry that turns one clothing item into a variant of
itself, for example rolling sleeves) and nothing else. A transaction whose extra is set, whose source and destination are the same player inventory and
whose item is a worn or carried clothing item, replaces the item by the named variant on the server (K9).

### K6 Item transaction: states and flow

1. **Request (client to server).** One request holds all entries. The server evaluates every entry (K7); the first failing entry rejects the whole request.
2. **Reject (server to client).** Body is just id and state 0 (2 bytes). A rejected request is not an error and does not touch the anti-cheat counters
   (**oracle** anti-cheat T2; 4 of 4 rejects had no log line).
3. **Accept (server to client).** Sent in the same server tick as the request, with state 2 and the whole request echoed (player, entries, flags with
   the duration set). The server stores the request with a start time (server clock) and an end time (start plus duration).
4. **Done.** When the server clock passes the end time the server performs the move (K9). On success it sends the request again with state 3 (same
   body, same duration) to the requester **if the requester is still fully connected**, and forgets the request. On failure it forgets the request
   and sends nothing: the requester discovers the failure by timeout (K11) or because the item never changed place (**source only**; not
   reproduced: needs a request that passes K7 and fails K9).
5. **Cancel (client to server).** A client that stops waiting sends state 0 (reject) with the id of the request (2 bytes: id, state). The server drops
   the stored request of that id for that connection. A request may be cancelled this way before the end time only; afterwards nothing is left to drop.
6. **Disconnect.** When a player leaves, every stored request that names that player or any of that player's containers is rejected and dropped.
7. **Done does not carry the items.** Other clients are told with 125/126 (inventory moves), 129/132 (floor pile changes). See K9 for who gets what.

**Oracle (anti-cheat T1 and run 20261108T041514Z-5f620f)**: accept comes within one tick of the request; the durations seen were 300 ms (axe from inventory to the
floor), 1,000 ms (axe from the floor to the inventory), 2,880 ms (plank into an empty duffel bag), 7,200 ms (the plank back).

### K7 Item transaction: what makes the server reject (state 0)

All of the following are source only except where marked; each is checked per entry, in this order. A request with zero entries is accepted and does
nothing (**source only**).

1. The sender's player reference (K1.1) names no player of its connection: the packet is dropped without an answer.
2. A container reference is unresolvable (K1.2): reject.
3. **Safehouse looting.** If the server option `SafehouseAllowLoot` is false and the source or the destination is a container that is not a character's
   inventory and stands in a safehouse square, the sender must be allowed to interact with that safehouse (owner, member, or safehouse not claimed)
   (default of the option: true, `spec/data/server-options.tsv`). Otherwise reject.
4. If the destination is empty (no container) and the request is not a pick-up/drop of an object (K10): reject.
5. An entry with an item id: the item must be in the source container (oracle: unknown id 987654 rejected; another player's item rejected, T2); the destination
   must accept the item (container type restrictions: an animal item only goes to the floor, a "Corpse" item does not go into a corpse, a container with an
   accepted-category rule or an accept function in its Lua definition); a bag may not be put into itself or into a container that is inside it (oracle: a bag
   into itself rejected); an item taken from the floor must actually be lying on the floor.
6. **Vehicle reach.** If the item is taken from, or put into, a vehicle part container, the sender must be within 5 tiles of the vehicle (distance between
   player and vehicle centre).
7. **Capacity.** For a destination that is a vehicle container, the item's unequipped weight plus the weight already promised to that container by other
   open requests must fit. For any destination that is not a character (a bag on the floor, a crate, a corpse), effective capacity (capacity of the
   container, raised for the sender's traits) must be at least the current weight plus the item plus the weight of the other open requests that target the
   same container. The check applies to a bag a player carries too (a bag has no parent object); it does not apply to the character's own main inventory (a player can overload).
8. **No double use.** An item (or a bag containing it, or a bag it is inside) that is part of another open request cannot be named again, except an
   "extra option" change of the same item. Same for a destination inside a container being moved.
9. **Floor drop.** The destination floor is resolved by the server, not taken from the packet: the drop square is the sender's own square if the floor there
   is solid, the square is not blocked, the sender can reach it (no wall, window or different staircase between), and it has room (the total weight of items
   on the square, minus the item itself if it already lies there, is below the floor capacity of 50 weight units, and the square is not the target of
   another open drop); otherwise the first of the eight neighbours in the order (-1,-1), (0,-1), (1,-1), (-1,0), (1,0), (-1,1), (0,1), (1,1) that satisfies the same.
   If none does: reject. (**oracle** anti-cheat T3: a drop asked for 30 tiles away landed next to the player. The neighbour order and the 50 are source only.)
10. A pick-up of an object that is not an item (a movable piece of furniture): see K10.

There is **no distance rule** between the player and ordinary source or destination containers (oracle T3: an item 30 tiles away was picked up). The
exception is K7.6 (vehicles) and the end-of-move check in K9.

### K8 Item transaction: duration

The server computes the duration when it accepts (milliseconds, whole number = 20 x the number of "ticks" below, the 20 being the length of a game tick in
ms at the fixed 50 Hz rate; the unit is the transaction's weight-based time). The largest entry decides. Per entry (source only; the formula reproduces all four oracle durations when the item weights are those of the item scripts):

1. If the sender has the "instant timed actions" cheat on (admin power `isTimedActionInstant`), the duration is 0.
2. Start with t = 120 and ratio = 1. If the source is the sender's main inventory: when the destination is inside the sender's inventory (a bag the sender carries) the ratio is the destination's fill ratio
   (current weight / capacity), but at least 0.4; when the destination is anywhere else t = 50. If the source is not the main inventory: when the source is not inside the sender's inventory and the destination is, t = 50;
   every other pair (bag to main inventory, bag to bag, world container to world container) keeps t = 120 and ratio 1. If the entry's containers cannot be resolved, t = 50.
3. t = t x w x ratio where w = the item's actual weight capped at 3. For an entry with no item (floor item named by -1, a pick-up from a world item or
   corpse): the item is the floor item and t stays 50 (no weight factor).
4. Destination the floor: x0.1 when the source is the main inventory, x0.2 when the source is another container not carried by the sender.
5. Trait "Dextrous": x0.5. Trait "AllThumbs" or awkward gloves worn: x2.
6. Destination or source the trade window container: t = 0.
7. Bulk shortcut: a pick-up of floor items whose weight is at most 0.1: when the player's previous transaction ended less than 2,000 ms ago and moved the same
   item type, and fewer than 19 items of that type were moved in that run, t = 0 (the run counter then increments); any other case resets the run.
8. An "extra option" change in the sender's own inventory: t = 0.
9. Duration = 20 x the largest t, as an integer number of milliseconds.

Checks: axe weight 3: floor drop 50 x 3 x 0.1 = 15 -> 300 ms (oracle); pick-up from the floor entry without item: 50 -> 1,000 ms (oracle); plank (weight 3) into an empty bag: 120 x 3 x 0.4 = 144 -> 2,880 ms (oracle);
the plank back out of the bag into the main inventory: 120 x 3 x 1 = 360 -> 7,200 ms (oracle). All four measured durations are reproduced.

### K9 Item transaction: what the server does at the end time

For each entry, in order. Source only unless marked.

1. The item is looked up again in the source container by id; the container is marked "explored" and "looted". An item missing now fails the transaction.
2. A food item gets the sender's name as its cook ("chef"). Items that update with time (not a food or drainable with a "replace on cooked" item) are
   brought up to date for the elapsed time before they move; clothing is dried to the current wetness.
3. **Object entries.** A request whose source container is an object without a container (type 3) is a movable-furniture request. It is passed to the
   server's Lua event `OnProcessTransaction` with the action name `scrapMoveable` (destination undefined), `pickUpMoveable` (destination a different
   object) or `rotateMoveable` (source and destination the same object; the direction is in the argument table) - the shipped
   `server/TransactionProcessor.lua` implements them. A destination that is an object (type 3) with an item is `placeMoveable`. A destination floor with a source
   player inventory is `dropOnFloor`: the item is first removed from the hands, the worn items and the attached slots, `OnClothingUpdated` is triggered,
   and the Lua function moves the item to the square chosen in K7.9.
4. **Extra option.** The item is removed from the hands and worn slots, replaced in the inventory by a new item of the named type that copies the old one's
   colour/condition, the old item is deleted with 126 and the new one added with 125 to the owner, worn items are re-worn and a clothing sync is sent;
   success means the new item is in the destination and the old is gone.
5. **Normal move.** Vehicle containers: the distance check of K7.6 is made again (5 tiles; failure fails the transaction). If the item is a world item
   (id -1): the world object is removed from the map (132 to the relevant clients) and the item is added to the destination container; a corpse taken as an item
   (id -1, source dead body): the corpse is removed (133 to all relevant clients) and the item ends in the sender's hands (both hands). Otherwise: the item is
   removed from hands/worn/attached slots (with a clothing sync to the others), removed from the source container, and told to the sender or to relevant
   clients with 126, added to the destination and told with 125. Destination floor: the item is added as a world item on the chosen square (the map-add path K25).
6. The move succeeds unless the source was a floor pile and the player is farther than 1.1 tiles from it (the check is made after the move and only makes the
   transaction report failure; the move itself is already done, **source only**).
7. Who is told: if the container belongs to a player (inventory or bag) only that player gets 125/126 for it; otherwise every client relevant to the container's
   square gets them. The requester also gets 120 done. A bystander sees nothing for a move between two containers that both belong to the requester.

### K10 Item transaction: oddities worth copying

- A transaction can name a floor pile as destination without any item in it; the server picks the square (K7.9). The packet's own square is ignored.
- The server never sends 120 to anyone but the requester. A client that wants to know about another player's move must watch 125, 126, 129, 132.
- A bag or item moved out of an inventory while it is the subject of a running action is not protected by this layer: the action's own `isValid` (Lua) is.

### K11 Item transaction: timeouts

The client forgets a request when the server clock is later than start + duration + 10,000 ms (or start + 20,000 ms when the duration is 0 or unknown); the server
forgets a request when it is done or rejected. No packet is sent on a client timeout (**source only**).

### K12 Lua API of transactions

`createItemTransaction(player, items, source, destination)` returns the id (0 when the local pre-check, which is K7.2, K7.5 and K7.7 run against the client's own
view, fails), `isItemTransactionConsistent(item, source, destination, extra, player)`, `isItemTransactionDone(id)`, `isItemTransactionRejected(id)`,
`getItemTransactionDuration(id)`, `removeItemTransaction(id, cancel)` (cancel true sends the reject of K6.5). The shipped timed actions
`ISInventoryTransferAction` and `ISGrabItemAction` wrap them: they start the timed action when the duration arrives and complete when done is seen.
The server fires the Lua events `OnProcessTransaction(action, player, item, source, destination, args)` (K9.3).

### K13 General action (121)

Body: id u8, state u8, player (K1.1). The client sends it with state 0 (reject) to cancel the running timed action (122/123/124) of that id: it is the
"stop" message. The server removes the action of that id of that player and runs its server stop hook. The server never sends 121 (handled-by S).
The client sends it from the Lua timed action's stop (when the player cancels or is interrupted) and only when the transaction id is not 0.
A cancel for an id that is unknown, finished, or belongs to another player is ignored (**source only**; the lookup keys on the player and the id).

### K14 Net timed action (122): layout

All timed actions of the shipped Lua are announced with 122 when a client starts them, unless the action sets `useCustomRemoteTimedActionSync`.
Common head (K13 and 123, 124): id u8, state u8 (0 reject, 1 request, 2 accept, 3 done), player (K1.1), and when the state is accept: duration i64 ms.
Request tail (state 1, client to server only): action class name (string), action name (string), arguments (a table in the in-game form, E4.3).
In the arguments table the keys are the names of the parameters of the class's `new` function (without the class itself), each value is the action's field of that
name, and the **order of the entries is the order of the parameters**: the server calls `new` with the values in wire order. Server answers (accept,
reject, done) have no tail.
Type codes of the argument table are E4.3 in the envelope spec; this spec adds the codes that carry game objects. The value is written after the type byte:

| Code | Value | Wire |
|---|---|---|
| 0 | i32 | 4 bytes |
| 1 | string | E2.7 |
| 2 | f64 | 8 bytes |
| 3 | table, world-save form (E4.1) | recursive |
| 4 | table, in-game form (E4.3) | recursive |
| 5 | bool | 1 byte |
| 6 | inventory item | container reference (K1.2) then item id i32 (the item is looked up by id in that container; items not in any container are looked up in the sender's inventory) |
| 7 | world object | object reference: kind u8 (0 none, 1 tile object), id i16 (index in the tile's list), and for kind 1 x i32, y i32, z i8 (the same shape as E4.5) |
| 8 | player | i16 online id, i8 local slot |
| 9 | container | K1.2 |
| 10 | body part | player (i16, i8) then i32 index into the body part list |
| 11 | vehicle part | vehicle id i16, part id string |
| 12 | vehicle | vehicle id i16 |
| 13 | square | x i32, y i32, z i8 |
| 14 | recipe | full item type string |
| 15 | blood body part type | i32 index |
| 16 | dead body | object id save (i16 id + u8 id type, as in [corpses](../save/corpses.md)) |
| 17 | animal | animal reference (see the animals spec of the vehicles-animals agent) |
| 18 | sprite config object info | string name |
| 19 | resource | entity net id i64, resource id string |
| 20 | hutch nest box | i32 index |
| 22 | evolved recipe | script full type string |
| 23 | fluid container | a type byte 6 or 7 then an inventory item (6) or a world object (7) as above |
| 24 | vehicle window | vehicle id i16, part id string |
| 25 | craft recipe | script full type string |
| 26 | list | i32 count, then the elements (see the note below the table) |
| 27 | null | no bytes |
| 28 | f32 | 4 bytes |
| 29 | i64 | 8 bytes |
| 30 | i16 | 2 bytes |
| 31 | u8 | 1 byte |
| 32 | map direction | u8 (index into the direction list) |
| 33 | state name | string |
| 36 | craft bench | entity net id i64, component id i16 |
| 37 | state stage | i32 |
| 38 | string map (E4.6) | |
| 39 | climb direction | i32 |
| 40 | enum | string type name then string value (**source only**, layout of this entry not reproduced) |

Codes 21, 34 and 35 are not used by this build (an attempt to save one throws; a reader must stop). A list (code 26) writes the count and, when the list is not empty, the elements one after another, each written as its type byte (the type of the
first element, repeated) followed by its value; the stock reader of this build does not read lists back (a request that holds a list is rejected). **Source only** for codes 7 and above:
the oracle sent only codes 1, 8 and 27. Keys are written as
code 1 (string), code 2 (f64) or code 0 (i32) in front of the key value.

### K15 Net timed action: server side flow

1. **Request (state 1).** The server reads the head, then builds the action: it looks up the Lua class by name, calls `<class>.new` with the arguments in order,
   keeps the returned table as the action, sets its `name` and `netAction` fields. The request is accepted only if the action table was built and its
   `character` field is the sender's player (oracle: an unknown class name rejected; a valid one accepted). Every other open action of the same player is stopped
   first (including running the stopped action's `serverStop`).
2. **Accept.** The server computes the duration (K16), runs the action's `serverStart` function if it has one, stores the action with start time = now and end
   time = now + duration, and sends the head with state 2 and the duration (i64) to the requester.
3. **Reject.** Any failure: the head with state 0, no tail. The client's action is then stopped.
4. **While it runs.** The server calls the action's `update` function each tick (nothing in the packet). Actions may call the Lua function
   `emulateAnimEvent(netAction, delayMs, eventName, parameter)` (or `emulateAnimEventOnce`) to fire the animation events the server does not play, to the action's
   `animEvent` function after the delay (repeating unless "once"). `netAction:forceComplete()` sets the end time to now; `netAction:getProgress()` returns elapsed/total.
5. **Done.** When now >= end time the server calls the action's `complete` function (a boolean). True: state 3 is sent to the requester (head only) and the action
   is dropped. False (or an error, or the function is missing): state 0 is sent and the action is dropped. A state-3 packet means "your client may finish the animation".
6. **Cancel.** 121 (K13), a second 122 request, a disconnect (the server rejects every action of the player), or 122 with state 0 from the client (same effect as 121).
7. The server also drops an action whose end time passed by more than the longest animation-event time (the "maximum duration") when the action's timeout flag function
   returns true (the default): source only.
8. The client side: the client adopts the duration from the accept (the Lua action's `maxTime` becomes duration/20 when the action had `-1` as its time); a client
   that sees done force-completes its own action, a reject force-stops it. A client waits for the server before finishing (`setWaitForFinished`).

### K16 Net timed action: duration

The duration in the accept is the action's `getDuration()` (Lua; in game ticks) times 20 ms, after `adjustMaxTime` has been applied on the server
(a Lua hook; the base class `ISBaseTimedAction` applies the mood, pain and temperature modifiers on the client in `create`/`adjustMaxTime`). A duration of -1 means
"until cancelled" (looped): the stored end time is then now + the maximum animation-event time, and the accept still carries -1 (oracle: not measured, the sit action
returned the looped duration, see run result below). Source only for the arithmetic; the Lua functions are the shipped ones and run unmodified. Oracle: see "Oracle results" for the sit action.

### K19 Build action (123)

Head as K14. Request tail: x f32, y f32, z f32, north bool, sprite name string, then one table in the in-game form (K14) with these keys: `Type` (the Lua class name of the
building object, string), `Name` (optional string), `Arguments` (a nested table holding the constructor arguments of that class by parameter name, in order, with the
value codes of K14). The server builds the object with `<Type>.new(arguments...)` (special case: for the type `TrapBO` the argument `player` is filled in with the
sender), sets `name` if given, and sets `player` to the sender. Accepted when the head is consistent and the object was built; then the server starts it (builds a
table `{x, y, z, north, spriteName, item}` for later), duration = (200 - 5 x the sender's Woodwork level) game ticks, 150 for the class `ISEmptyGraves`, 1 in
instant mode, minus 50 when the sender has the "Handy" trait, times 20 ms. At the end time the server (1) with a stone hammer in the primary hand has a chance of
1 in the item's condition-lower chance of lowering the hammer's condition by 1 (then sends 149 for it), (2) fires the Lua event `OnProcessAction("build", player, args)`
whose shipped handler (`shared/ActionManager.lua`, function `Actions.build`) calls the object's `create(x, y, z, north, spriteName)` on the server and marks the zone
as built in (the building Lua then adds the objects with the packets of [sync-world-objects](sync-world-objects.md)). It always answers done (state 3). While the build
runs the server keeps the player's metabolic target at "heavy work". The client function is `createBuildAction` (Lua global).
Source only: not driven by a bot (needs a full building object); the head and tail layout comes from the client and server code and the Lua handler.

### K20 Fishing action (124)

Head as K14. Then content flags u8: 1 start fishing, 2 stop, 4 update fish, 8 update bobber parameters, 16 create bobber, 32 destroy bobber. By flag:
1: rod item id i32, the square (K1.7 three f32); 4: bool has fish, and if set a Lua table in the world-save form (E4.1) holding the fish's data, then the fish item as a
sized item (K1.4); 8: i32 1 or 0 "catch fish started". The client sends 1 to start (state 1) and, while it fishes, 8 with state accept when its bobber's catch state changes.
The server accepts a start by creating a Fishing rod object in Lua, aiming it at the square and casting; the action never completes on its own (duration 100,000 ms); the
server runs the rod's `update` each tick and when the bobber's fish changes sends 4 (the fish and its item) with state accept to the client. On receipt the client
triggers the Lua event `OnFishingActionMPUpdate(table)` (fields `player`, `Reject`, `UpdateFish`, `UpdateBobberParameters`, `CreateBobber`, `DestroyBobber`,
`CatchFishStarted`, `fish`, `fishItem`); the server triggers the same event for a client update (flag 8). A stop is 121 or a reject. `startFishingAction(player, rod, square, bobber)`
is the Lua call and `getPickedUpFish(player)` returns the fish item the server last offered. Source only (needs a fishing rod and a water square; **not driven**: only 217/218
packets were seen, the fishing data of the world is in [sync-world-objects](sync-world-objects.md) O60).

### K21 Add items to container (125)

Container reference (K1.2) then the item list (K1.5). Server to client only. The client adds each item to the container named; an item whose id is already there is
ignored (logged as a duplicate), except when the container is a dead body, where an inner bag's contents are replaced instead. The container is marked explored.
If the container reference is a floor pile and the pile's first item is a bag, the items go into the bag (so a bag lying on the floor can be filled). A mannequin
object wears an item it receives. Open action tables that hold an old copy of an item (same id) are rewritten to the new object. After the add, a vehicle part
container recomputes its content amount. Delivery: to the owner only when the container is a player's inventory or a bag in it; otherwise to every client relevant
to the position of the container's object (the object's tile, or the tile of the floor item that holds a bag). **Capture**: 635 packets decode to the packet end
(2,562 items; item-records I14), 215 of them in cap12 sent while the client loaded containers (type 4 containers only).

### K22 Remove items from container (126, 128) and contested items (135)

126 and 128 have the same layout: container reference (K1.2), count i16, that many item ids i32 (**capture**: 27 packets, bot run; the earlier second-set I4). 128 is the same
packet with the capability and the server routine of 126 (nothing in this build sends it from the shipped Lua). Server to client: the client removes each item by id and marks the
container explored (a missing id is ignored). Client to server: only a sender with both EditItem (to deliver the packet) and AddItem (to have it applied) is processed. Otherwise
the packet is a capability violation ([anti-cheat](anti-cheat.md) K). A processed removal: the server removes each id from the container (marks it explored and looted), relays the
same packet to every other connection relevant to the container's position, and for the ids that were **not** in the container sends 135 to the sender (the ids as i16 count and
i32 ids; reliable, channel 0). The client answers 135 by removing those ids from the inventory of each of its local players, searching bags recursively. The server logs the removal
in its item log (a line per call: connection id, user name, "container -N", the coordinates and the set of full item types).
**Oracle** (run 20261108T041514Z-5f620f): see the result lines in "Oracle results" below.

### K23 Replace item in container (127)

Container reference (K1.2), old item id i32, the new item as an unsized item body (K1.3). Server to client only. The client removes the old item by id, adds the new one, marks the
container explored and rewrites queued actions that referred to the old item. Used by the server when an item changes type in place (`sendReplaceItemInContainer`).

### K24 Request items for container (134)

Client to server. Body: player slot i16, container reference (K1.2). Sent by the client's Lua `container:requestServerItemsForContainer()`, which the shipped inventory page calls when the player
selects a container button whose container the client has not marked explored (and which `server/ISObjectClickHandler.lua` calls for a clicked object); the client marks it explored right away. The server resolves the container; if it exists and has not been "explored" it marks it
explored, rolls its loot ("fill container": the loot tables of the item distributions, with the sender as the looting character), and sends 125 for **all** items of the container to every client relevant to its position (including the requester). If the container
is already explored nothing happens and nothing is answered (a second client asking later gets nothing: it sees the contents from the 125 that the first request produced only if it was relevant then, otherwise it has to wait for the chunk data of the next load, **source only**).
**Capture**: 1 request in cap12 (a type-4 container) answered by 125. **Oracle**: see results (the desk added by the admin).
The other source of loot is the server itself: when the server spawns a grid square from disk for the first time, every container on it that is not explored is filled and sent with 125 to the clients relevant at that moment (cap12: 215 such packets in the first 40 s).

### K25 Add item to map (129)

Server to client. The body is a **world object record** of a tile object: u8 1 (present), u8 class id, the object's own save (a floor item: item-records `chunk-files.md` C10 class 6, others by
class), followed by the 18-byte trailer: x i32, y i32, z i32 of the square, object index i32 in the square's object list, u8 "is a special object" (1 when the object is also in the
square's special-object list, as radios and generators), u8 "is a floor item" (1 when it is in the square's floor-item list). Item-records I14 saw (0,1) for floor items and (1,0) for special
objects. The client creates the object, puts it on the square at the given index and recalculates the square, the neighbours, the roof, light, collision and path-finding and the generator network
(not for floor items), fires `OnContainerUpdate` for a floor item or an object with a container, and `OnObjectAdded` for all. A client whose square is not loaded yet delays the packet.
Who sends it: the server, to the clients relevant to the square, for (a) a floor item added at run time (a player drop is a transaction K9.5; the Lua call is `sq:AddWorldInventoryItem(...)`),
(b) `IsoObject:transmitCompleteItemToClients()` for any object the server code or Lua wants a client to see completely (hutches, new light switches, trap objects), (c) the game objects a client asks for
with 130. **Capture**: 54 packets in cap12, 155 decode to a floor item plus the 18-byte trailer (item-records I14).

### K26 Add object to map (130)

Client to server (handled-by SC but only the server acts on it in this build). Body: square (K1.7, three f32), sprite name string. Needs the AddItem capability (the debug tile
placement tool of the admin panel). The server looks the sprite up by name; if found, creates the tile object (the same constructor the map loader uses, so a door sprite becomes a door,
a container sprite a container...), recalculates the square and its neighbours and sends the same packet to every client relevant to the square, **including the sender**. A client
receiving it triggers `OnTileObjectAdded(square, spriteName)`; it does **not** create the object itself: it learns the object from the following chunk-object packets (197, 199) when
needed. Lua: `sendAddObjectToMap(square, spriteName)` (client only; the server-side call does nothing). **Oracle**: run 20261108T041514Z-5f620f step "130" (see results).

### K27 Corpses on the map (131, 133): item and map side

**131 (server to client, relevant clients; reliable ordered, channel 0).** Body: dead-body object id (i16 id and u8 id type, always 4), the dead character's online id i16 (the zombie's
or player's id, 0 or -1 when it has none), x i32, y i32, z i8, then the dead body as a world object record like 129 (class 11 in the observed packets: u8 1, u8 11, the record of
[corpses](../save/corpses.md)) with its 18-byte trailer. Client to server: a client may send 131 for a corpse it created (a player corpse from a death, a killed zombie): the server creates the
body on the square (checking nothing else), changes the id if the object id manager gave a new one (then sends the object-id change 200 with change kind OBJECT_ID to the sender if
relevant), logs `corpse +1` with the coordinates, and relays the packet to every other relevant client. The corpse carries its container: a dead player's inventory is part of the body record
(the contents, `[corpses](../save/corpses.md)`). **Capture**: 33 packets of 1.0 to 1.4 KB in the bot runs (zombies killed by the server). The vehicle/animal/zombie-state side is not here.
**133 (both ways).** Body: dead-body object id (i16 + u8), the character id (kind u8: 1 player, 2 zombie, 3 animal; id i16). Server to client: the client removes the corpse of that id. Client to
server: allowed only for a role with the capability to manipulate zombies (zombie corpse), animal cheats (animal corpse) or connect-with-debug (player corpse); the server removes the body
and relays 133 to relevant clients. Players do not send it in normal play: a corpse picked up as an item goes through 120 (K9.5) and the server sends 133 to all relevant clients.

### K28 Remove item from square (132)

Server to client only (handled-by C; a client that sends it is ignored). Body: x i32, y i32, z i8, object index i16. The client removes the object at that index of the square's object
list (a floor item, a radio object also removes its linked radio object, a door removes its siblings) and clears the item's floor link, then fires `OnContainerUpdate` for a floor item or
container object. A client whose square is not loaded delays the packet; an index outside the list is ignored. The server sends it when it removes a world object: a floor item picked
up (K9.5), a world object removed by Lua `sq:transmitRemoveItemFromSquare(object)`, a map object removed by a player action. Before removal the server logs it in the item log ("floor -1 x,y,z [type]") or map log.
**Capture**: 14 packets, 11 bytes each; **oracle** anti-cheat T5: one per pick-up.

### K30 Item stats (136)

Both directions; relayed. Body: container reference (K1.2), item id i32, condition i32, uses i32, used delta f32, bool is-fluid-container (and if set the fluid container state: the
save of a fluid component, a list of fluids with amounts: see [sync-world-objects](sync-world-objects.md) O40), heat f32, bool is food, and if food a bit header (K1.6, 4 bytes) followed by the
fields in the bit order, then the item's display name string and the unmodified weight f32, then bool is wet (and if set the wetness cooldown f32).
Food bits and their fields (the field is present when the bit is set): 1 frozen (none), 2 tainted (none), 4 cooked (none), 8 burnt (none), 16 cooking time f32, 32 minutes to cook f32, 64 minutes to burn f32,
128 hunger change f32, 256 calories, proteins, lipids, carbohydrates (4 x f32), 512 thirst change f32, 1024 flu reduction i32, 2048 pain reduction f32, 4096 endurance change f32,
8192 food sickness change i32, 16384 stress change f32, 32768 fatigue change f32, 65536 unhappiness change f32, 131072 boredom change f32, 262144 poison power (u8; always set),
524288 poison detection level (u8; set unless -1), 1048576 alcoholic (none), 2097152 base hunger f32, 4194304 extra items (u8 count, strings), 8388608 spices (u8 count, strings),
16777216 custom name (none), 33554432 fertilised (i32 fertilised time). The fields are written in this order of the code: all bits up to 8388608 in bit order, then fertilised time (if bit 33554432),
and the custom-name bit carries no data, so the field order equals the bit order. Then name string and actual weight f32.
The client applies every field (condition, uses as a fraction of the maximum for a drainable, fluid, heat, the food fields, wetness).
Server handling of a client's 136: the item is found in the sent container by id, the stats are applied (**the client's values are trusted without any check**), and the same packet is
relayed to every other relevant client (relevant to the container's square, or to the player's position for a player's container). The server itself sends 136 when Lua calls
`sendItemStats(item)` (to the owner for an inventory item, to relevant clients for a floor or container item; to everybody for an item in a bag whose outermost container is not a floor),
when an evolved recipe changes a food, and when a food's state changes (cooked, frozen, rotten). **Capture**: 9 server packets (234 bytes) in the bot runs. Quirk: the server trusts
the client's stats; see the registry row `Q...` requested in the fragment.

### K31 Sync item fields (149)

Both ways; reliable (not ordered) on channel 1. Body (all fields are always present): player (K1.1), container reference (K1.2) of the item's container, item id i32, condition i32,
head condition i32, remote control id i32, uses i32, current ammo count i32, repair count i32, bool tainted water (always 0), wetness f32, dirtiness f32, blood level f32, bool custom colour,
colour i32 (ABGR), hunger change f32, actual weight f32, weight f32, already-read pages i32, bool custom name (and if set the custom name string), custom page count u8 and that many page strings
(0 when none), attached slot i32, attached slot type string, attached-to model string, bool has fluid container (and if set the fluid container state, O41 of sync-world-objects), the sharpness f32 **only if the item has
a sharpness** (so the reader needs the item script), bool has mod data (and if set the mod data table in the world-save form E4.1), bool favourite, bool has item visual and if set for each
body-part-for-blood slot (the 17 slots in blood order, see [item-records](../save/item-records.md) I10) a flag byte (1 basic patch, 2 denim patch, 4 leather patch, 8 hole, 16 dirt, 32 blood)
followed by f32 dirt if bit 16 and f32 blood if bit 32, then clothing patch count u8 and per patch: body part index u8, tailoring level u8, fabric type u8, bool has hole; then bool map data and,
for a map item, the map-symbols save.
Server handling of a client's 149 (**source only**): it finds the item in the named container, applies only these fields: condition, head condition, remote control id, repair count, custom name,
favourite, weapon blood level (hand weapons only), pages and custom pages (literature), attached slot, slot type and model, patches, and mod data (replaced wholesale); it does **not**
take uses, ammo (the server keeps its own ammo count), wetness, dirtiness, weight, colour, hunger or sharpness. When the item's condition equals its maximum and the sender has EditItem, a
clothing item is fully restored (rips repaired). If the item's container is a world container with no parent object (a floor pile), the packet is relayed to every other relevant client; for a player's container
nothing is relayed (the client packet only informs the server). Server to client (Lua `syncItemFields(player, item)`; also called by the server for repairs, bandaging, sharpening, clothing
changes): the client applies **all** fields (condition, uses, ammo, repair, weight, colour, wetness, dirtiness, blood, name, favourite, pages, slots, sharpness, patches, mod data) and resets the
owner's model. A packet naming an item the receiver does not hold is dropped with an error (**source only**: the stock receiver throws on the missing item).
The sender of `syncItemFields` from a client is only honoured as above for the local player (a client `syncItemFields(otherPlayer, item)` sends nothing).

### K32 Sync item activated (143)

Both ways, reliable ordered, channel 1. Body: player (K1.1), item id i32, activated bool, uses i32 (the item's current charge count). A client sends it when it switches an item that can be switched on (torch,
flashlight, radio) on or off; the server accepts it when the player is relevant to the receiver (that is, the receiving connection covers the player's position), the item is in the player's
inventory (searched recursively) and the item can be activated; it sets the flag and the uses and relays to every relevant client (including the sender). Otherwise it is ignored (logged only).
The client applying it: for a remote player the item is searched in the hands and attached slots only; the state change plays the on/off sound. Lua: `syncItemActivated(player, item)`.
**Oracle**: see results.

### K33 Alarm clocks (140, 141)

Both ways, reliable. 140 body: player (K1.1), item id i32, stop-ringing bool, and when the bool is false: hour i32, minutes i32, force-do-not-ring i32, alarm-set bool. 141 body: x i32,
y i32, z i8, item id i32, stop-ringing bool and the same four fields when false. A client that edits a clock it holds (in its inventory, or on the floor) sends 140 (inventory) or 141 (floor) with the new
time and set flag; the server checks the sender is relevant to it, applies the values, and sends it to every relevant client (140: relevant to the owner's square; 141: to the floor square),
including the sender. A stop-ringing message makes the clock stop ringing and ignores the other fields. The item is found by id in the owner's inventory (top level) for 140, among the floor items of the square for 141. The Lua calls
`item:syncAlarmClock()` and `item:syncStopRinging()` (class AlarmClock, AlarmClockClothing) choose the packet. **Oracle**: see results.

### K34 Extended placement (142)

Both ways, reliable. Body: x i32, y i32, z i8, item id i32, offset x/y/z (3 x f32), rotation x/y/z (3 x f32). The receiver clamps the offsets into [0, 1] and the rotations into [0, 360] before applying. The
client sends it when the player places a floor item in a precise position/rotation (the shipped place-item cursor); the server finds the floor item by id on the square, applies the values and relays to
every other relevant client (not to the sender). A packet whose square is not loaded or whose item is not on that square is dropped.

### K35 Item mod data (150) and hand weapon fields (151)

Server to client only (handled-by C). 150: container reference (K1.2), item id i32, the item's mod data table (world-save form E4.1, replacing the table). Lua `syncItemModData(player, item)`
(server; sends to everyone relevant to the player's position). 151: player (K1.1), container reference (K1.2), item id i32, ammo count i32, round chambered bool, contains clip bool, spent rounds i32, spent
round chambered bool, jammed bool, max range f32, min range (ranged) f32, clip size i32, reload time i32, recoil delay i32, aiming time i32, hit chance i32, min angle f32, min damage f32, max damage f32, attachment count u8 and
per attachment an unsized weapon part item body (K1.3 without the present bool: registry id i16, save type i8, the part's own bytes), bool has mod data and, if set, the mod data table. Lua
`syncHandWeaponFields(player, weapon)` (server only; sent to the owning player). **Capture**: 2 packets of 63 bytes each in the bot runs (a baseball bat, no attachments, no mod data).

### K36 Broken glass (137)

Both ways, reliable. Body: x i32, y i32, z i8. A client sends it when it breaks glass on a square; the server adds broken glass to that square (the effect is local to the square: the next player to walk there can cut
their feet) and the square sends 137 to every client relevant to it. Client to server is a trusted report with no check. **Capture**: 18 server packets (9 bytes each).

### K37 Explosive trap (138)

Server to client only. Body: x i32, y i32, z i8, bool new item; and if set: player (K1.1) and a sized weapon item (K1.4). The client creates a trap object with that weapon on the square and, if the weapon explodes
at once (a molotov), triggers it. When the bool is false the packet is the "trigger the explosion" message for the trap already on the square. The server sends it to all connected clients (not only the relevant ones)
when a molotov cocktail lands and when an armed trap is triggered. Clients do not send it (handled-by C).

### K38 Sledgehammer destroy (139)

Body: x i32, y i32, z i8, object index i16 (as 132). Client to server. Needs the UseDebugContextMenu capability (oracle: an ordinary role is kicked at once with `UI_Policy_Kick`, and the object stays). **This packet is the debug tool, not the player's sledgehammer**: the
shipped debug context menu calls `sledgeDestroy(object)` (Lua global; it sends only when the server option `AllowDestructionBySledgehammer` is true on the client's copy of the options). The ordinary sledgehammer is a net timed action (K14): the class
`ISDestroyStuffAction` runs `complete` on the server, which removes the objects itself (garage doors, double doors, stairs, graves as groups; walls handled by corner), after checking the sledgehammer is in range (or the build cheat) and, when
`SledgehammerOnlyInSafehouse` is true (default false), that the sender has the UseBuildCheat capability or stands in a safehouse they may use. Its removals go out as 132 (K28).
For an accepted 139 (the capability held, option true; if the option is false the server logs an error and ignores the packet) the server removes the object from the square exactly as for a map removal (logs it in the map log, removes the object from the world, recomputes the
square, path-finding, collision, the iso regions and generator networks) and sends the same packet to every client relevant to the square, including the sender (oracle: the admin's packet came back to the admin and to the other bot).

### K39 Send item list net (300)

Both ways, reliable. Body: bool has receiver and, if set, receiver online id i16; bool has sender and, if set, sender online id i16; session id string; bool has custom string and, if set, a custom string; the item list (K1.5).
A client sends a list of items to another player (trading windows and mods): receiver name set. The server forwards it to the connection(s) that own the receiver (for a missing receiver: to every connection except the
sender) with the same body, and the client fires the Lua event `OnReceiveItemListNet(sender, items, receiver, sessionID, custom)`. When the receiver is not set the server itself fires the event for the sender's list.
Lua: `sendItemListNet(sender, items, receiver, sessionID, custom)`.

### K40 What a late joiner gets

A client that connects (or walks) into range gets items and containers only through the chunk stream and the lazy packets:

1. **Chunk data (40)** carries every tile object of the chunk, including floor items and the contents of containers, in the map save format ([chunk-files](../save/chunk-files.md)). A container that was never
   generated is empty and flagged unexplored; the client Lua asks 134 (K24) when the player opens it, or the server fills it when it loads the square (K24) and sends 125.
2. **125** for the loot generated at square-load time (cap12: 215 packets during the first 40 seconds), sent to the clients relevant at that time.
3. **129/132/131/133/130** are live events only; a late joiner never receives them for things that happened before it connected: the chunk data has the state.
4. **Chunk object state (215)** for the dynamic state of doors/windows/radios (see [sync-world-objects](sync-world-objects.md)), requested with 216.
5. A client that receives a container update (125/126/127) for a square it has not loaded delays the packet until the square arrives (**source only**: the packet holder re-presents it per square).
6. Items in a player's own inventory come with the player's data at login (the saved player), not with 125.

### K41 Floor item lifetime and removal

Floor items persist in the chunk save. Items are removed from the world only (a) by a transaction (K9), (b) by Lua (`transmitRemoveItemFromSquare`), (c) by `RemoveItemFromSquare` at load time under the sandbox rules below,
(d) by corpse removal (the corpse's items go with the corpse). Rule (c), applied each time a square is loaded from disk and **not** while the server runs: a floor item is dropped when it was placed by a player or
game code that recorded a drop time (the drop time is the world age in hours when it was placed; -1 = unknown) and, with H = `HoursForWorldItemRemoval` (sandbox, default 24 hours, 0 = never) and L = `WorldItemRemovalList`
(default "Base.Hat, Base.Glasses, Base.Maggots, Base.Slug, Base.Slug2, Base.Snail, Base.Worm, Base.Dung_Mouse, Base.Dung_Rat", `spec/data/sandbox-options.tsv`), and B = the blacklist toggle `ItemRemovalListBlacklistToggle`
(default false): the item is dropped when the world age is above drop time + H, H > 0, the item has a known drop time, and its full type is in L (when B is false) or not in L (when B is true); an item whose
**type prefix** (the part of the full type before the first underscore) is in L (B false) / not in L (B true) is dropped without the time and drop-time conditions. Items flagged "ignore sandbox removal" (set by Lua)
are exempt. Obsolete item scripts are dropped on load. **Source only** (needs a multi-day server run to observe).
Corpse removal after `HoursForCorpseRemoval` (sandbox, default 216 hours, -1 never) is the server's chunk logic and removes the body with 133; `RemovePlayerCorpsesOnCorpseRemoval` (server option, default false) makes
player corpses subject to it. `ItemNumbersLimitPerContainer` (server option, default 0 = no limit, max 9000) caps the item count of a container refilled by loot. `TrashDeleteAll` (default false) deletes the whole
trash can when emptying it by the Lua `emptyTrash` change.

### K42 Drop on death

A dying player's inventory (worn clothes, hands, bags and their contents) is moved into the body's container by the server when the body is created; the body is then announced with 131 (K27). With the server option
`DropOffWhiteListAfterDeath` (default false) the player is removed from the whitelist when they die (not an item rule). Nothing in this layer lets a client choose what drops. The corpse's container capacity is 8 for the
purpose of the contents refresh (change CONTAINERS on a dead body). **Source only**; the corpse record and container are in [corpses](../save/corpses.md).

## Ranges and edge cases

- Maximum item ids: i32, unique in the world (the server allocates). A client never invents an item id. The id -1 in an entry means "the floor item or corpse named by the container".
- A packet naming a container or item that no longer exists is dropped silently on the client (125 duplicate ids are logged) and rejected on the server (120). A bag removed while a transaction is open: the request is
  rejected at the end (the item is looked up again).
- Several local players on one connection (split screen): the player reference selects which; the server accepts slot 0 to 3.
- 120 requests are not re-ordered: the transactions of different players run in parallel; each tick the server examines all stored requests whose end time passed, in arrival order.
- The reliable ordered channel 1 delivers 125/126/129/132/120 in the order sent, so a pick-up (132) cannot overtake the drop (129) that preceded it.

## Randomness

Loot generation (K24) and which neighbour square a drop falls on are the only random-looking parts, and only loot is random: see the distribution spec of the item distributions. Hammer wear in K19: one in the
hammer's "lower chance of condition" value per hammer swing; the value is a data property of the item (`ConditionLowerChanceOneIn`).

## Lua-visible API

Server and client globals used by the shipped Lua across the network: `createItemTransaction`, `isItemTransactionConsistent`, `isItemTransactionDone`, `isItemTransactionRejected`, `getItemTransactionDuration`,
`removeItemTransaction`, `createBuildAction`, `isActionDone`, `isActionRejected`, `getActionDuration`, `startFishingAction`, `getPickedUpFish`, `emulateAnimEvent`, `emulateAnimEventOnce`,
`sendAddItemToContainer`, `sendAddItemsToContainer`, `sendRemoveItemFromContainer`, `sendReplaceItemInContainer`, `sendItemsInContainer`, `sendItemStats`, `syncItemFields`, `syncItemModData`, `syncHandWeaponFields`,
`syncItemActivated`, `sendAddObjectToMap`, `sledgeDestroy`, `sendItemListNet`, `sendAttachedItem`; methods `IsoGridSquare:AddWorldInventoryItem`, `IsoGridSquare:transmitRemoveItemFromSquare`,
`IsoObject:transmitCompleteItemToClients`, `AlarmClock:syncAlarmClock`, `AlarmClock:syncStopRinging`; events `OnProcessTransaction`, `OnProcessAction`, `OnContainerUpdate`, `OnObjectAdded`, `OnObjectAboutToBeRemoved`,
`OnTileObjectAdded`, `OnReceiveItemListNet`, `OnFishingActionMPUpdate`, `OnClothingUpdated`. Shipped files that implement the actions: `shared/TimedActions/*.lua` (240 classes define `complete`), `shared/ActionManager.lua`,
`server/TransactionProcessor.lua`, `client/TimedActions/ISInventoryTransferAction.lua`, `ISGrabItemAction.lua`, `client/BuildingObjects/TimedActions/ISBuildAction.lua`.

## Harness

`python3 tools/oracle/mp_objects_run.py` (oracle run), `tests/oracle/multiplayer/objects/check_items.py` (decodes the golden packets with `tools/protocol/mp_codecs/objects.py` and compares to the layouts above),
and the earlier `tests/oracle/ownership/net_run.py items`.

## Oracle results

Run `20261108T041514Z-5f620f` (golden `.local/golden/multiplayer/objects/20261108T041514Z-5f620f.json`, capture `.local/captures/net-20261108T041514Z-5f620f`), stock server in non-debug mode, bots `ann` (ordinary), `admin` (admin role), `bob` (joins last),
three throw-away bots `vic1`, `vic2`, `vic3`. An earlier run (`20261108T040339Z-37f647`) gave the same results for the steps it reached. `check_objects.py` decodes and re-encodes all 400 stored server packets with 0 differences.

| Step | Result |
|---|---|
| server adds a floor item (Lua `AddWorldInventoryItem`) | 129 to both bots, 152 bytes: object record `01 06` (present, class 6) with the item, trailer square 10641,9400,0, index 2, special 0, floor item 1 (K25) |
| server removes it (`transmitRemoveItemFromSquare`) | 132 to both bots, 11 bytes (K28) |
| server adds a plain tile object and calls `transmitCompleteItemToClients` | 129 to both, 25 bytes: `01 00` (class 0) + a 5-byte record, trailer index 1, special 0, floor item 0 |
| `sendAddItemToContainer` x2, `sendReplaceItemInContainer`, `sendRemoveItemFromContainer` on ann's inventory | 125 (86 bytes, container `07 0000`, u16 1 group, n=1, sized item), 127 (81 bytes), 126 (9 bytes) to **ann only**; admin received none (K21 to K23) |
| `syncItemFields` on a duffel bag | 149 (134 bytes) to ann only; the decoded fields match K31 (custom name "pzr bag", favourite, mod data in the tail) |
| `sendItemStats` on a cooked steak | 136 (82 bytes) to ann only; bit header 0x002501F4: cooked, cooking time 50, minutes to cook 50, minutes to burn 70, hunger change -0.4, nutrition (220, 31.62, 9.35, 0), unhappy change 2, base hunger -0.4, poison power 0; name "Steak", weight 0.3 (K30) |
| `syncAlarmClock` (07:30, set) and `syncStopRinging` | 140 to **both** bots (20 bytes and 7 bytes): item id, stop false, hour 7, minutes 30, force 0, set 1; then stop true (K33) |
| ann sends 143 for her torch | 143 (11 bytes) echoed to ann **and** admin (K32) |
| ann sends 142 for a floor item | 142 (35 bytes) delivered to admin only, not echoed (K34) |
| admin sends 130 (sprite `location_community_school_01_7`) | 130 (44 bytes) delivered to **both**, sender included (K26) |
| admin sends 139 for that object | 139 (11 bytes) delivered to both; removal itself not read back |
| admin sends 126 for ids not in its inventory (999999) | admin gets 135 with the id list (6 bytes); ann gets the relayed 126 (9 bytes) naming the admin's inventory (`07`, player 4): the relay for a player's inventory goes to the other connections too (K22) |
| ann sends 137 for a square | 137 delivered to both, sender included (K36) |
| ann sends 134 for an unexplored desk | 125 (142 bytes) to **both**: container `04` x,y,z, object index 1, container index 0, 5 items (K24) |
| ann sends 122 for ISSitOnGround (character = herself, bed = null) | 122 accept to ann, 12 bytes: id 7, state 2, player 0, duration -1 (K15, K16); no done follows (looped) |
| ann sends 121 (reject) for id 7 | no reply, no packet to anyone |
| ann sends 122 for the unknown class ISNoSuchAction | 122 reject, 4 bytes: id 8, state 0, player 0 (K15.1) |
| server `syncHandWeaponFields` on a baseball bat | 151 (63 bytes) to ann: max range 1.25, min angle 0.75, damage 0.8 to 1.1, 0 attachments, no mod data |
| `vic1` sends 130, `vic2` sends 139, `vic3` sends 126, all without the capability | each is kicked at once with the description `UI_Policy_Kick` (the first capability violation kicks, [anti-cheat](anti-cheat.md) K); the 139 changed nothing (object count 2 before and after); 126 did not reach the others |
| `bob` joins after all of the above | in his first 60 s: 40 x 250 chunk pieces, 193 x1, 215 x53, 197 x3 (the hutch), 19 x2 ... and **no** 125, 126, 127, 129, 130, 132, 137, 139, 140, 142, 143, 203 (K40) |
| transaction durations (anti-cheat T1, run 20261105T003037Z-99ad47) | 300, 1,000, 2,880 and 7,200 ms, all reproduced by K8 |

## Not specified (open)

- The transaction failure path of K6.4 (accepted but failing at the end): not reproduced.
- Layout of the list type 26 and the enum type 40 of K14, the animal reference (17), and every type code above 6 of K14 beyond the oracle's 1, 8 and 27: source only.
- The compact colour format inside a fluid instance and the numbering of fluid type ids (136, 149): O41 of [sync-world-objects](sync-world-objects.md) gives the container layout.
- Map item (map symbols) bytes in 149.
