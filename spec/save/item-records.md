# Item records: the "item save format"

Ledger ids: save.items.record.001, save.items.container.001, save.items.net.001          Tier: exact
Pinned build: 42.22 (build 26221929), save version 251. Encodings: [primitives](primitives.md). Provenance: `spec/PROVENANCE.md`,
entry "spec/save/item-records.md". Reference codec: `tools/save/items.py`; checker `tests/oracle/save/check_save.py`.

This is the byte layout of an inventory item as the game stores it in a container, on the floor, in a vehicle part, in a
player's inventory and (identical bytes) in the network packets that carry items. It answers the "item save format" that
`spec/protocol/packets-second-set.md` leaves open for packet types 125 and 129 (and the item parts of 19 and 131).

## Behaviour

An item is stored as a short **identity** (registry id, item id), then only the properties that differ from the item
script's defaults; a property at its default is not written. Identical items in one container are written once with a
count and the extra item ids. Items that contain items (bags) store the inner container recursively.

## Inputs

The item's **registry id** (an i16 from the world dictionary, `world-dictionary.md`) names the item type; the **item kind**
(which extras follow the common part) is the `ItemType` of that type's item script (`spec/data/item-scripts.md`): measured over
all 5,092 stock items, the script type and the kind agree one to one (table I5). A reader therefore needs the world dictionary and the
item scripts to find the kind of an item; it does not need either to find the **end** of an item, because every stored item
has a length prefix (I2) except the attachments inside a weapon (I9).

## Rules

I1. **Container record** (also the record of a container inside an object, of a bag's inner container, and of a vehicle part
    container):

    | Field | Type | Notes |
    |---|---|---|
    | type | string | the container's name ("crate", "fridge", "inventorymale", "floor", "composter", ...) |
    | explored | u8 | 1 when the loot for this container has been generated (or it never needs any) |
    | group count g | u16 | number of item groups below, not of items |
    | g groups | | I2 and I3 |
    | looted | u8 | "has been looted" |
    | capacity | i32 | |

    Source: 2,562 captured container item lists and every container of the golden worlds round-trip.
I2. **Group**: i32 count n (at least 1), then one **sized item**, then n - 1 i32 item ids (the ids of the second to n-th item). The n
    items are identical in everything but their ids. **Sized item** = i32 byte length L, then L bytes of item body (I4 onward). On
    reading, the body must end exactly at L (a mismatch is corruption). Source: groups with n = 1 5,414; n = 2 393; n = 3 88; n = 4 22; n = 5 10;
    n of 6 or more 16 (golden worlds).
I3. **Which items are identical.** Two neighbouring items of one type are written as one group when their bodies are byte-equal with their ids
    set to 0 (source only: for bags, only when both are empty). A reader must expand a group into n items, each with its own id. Equipped items of
    the character being saved are never grouped (source only). Source: the golden groups with n above 1 (529 of them).
I4. **Item body** (the common part, every kind):

    | Field | Type | Notes |
    |---|---|---|
    | registry id | i16 | I5 |
    | save type | i8 | always -1 in this build |
    | item id | i32 | the item's own id, unique in the world; a group's first item |
    | header H | u8 | bit 1 use count follows; bit 2 "no data" (reserved); bit 4 condition follows; bit 8 visual follows; bit 16 colour follows; bit 32 item capacity follows; bit 64 second-level word follows |
    | use count | if bit 1: i32 | for drainables and stacks (version 220 and later; i16 before) |
    | condition | if bit 4: i8 | |
    | visual | if bit 8: visual record I10 | clothing look |
    | colour | if bit 16: 4 x u8 | |
    | item capacity | if bit 32: f32 | |
    | second-level word B | if bit 64: u32 | |

    Absent fields mean the script default (use count 1, condition at maximum, no colour, capacity -1). Header bits seen (6,098 items): 1 (1,230),
    4 (60), 8 (542), 16 (87), 64 (6,098). Bit 32 never.
I4b. **Second-level word B** fields, in ascending bit order (bits without a listed field carry no data):

    | Bit | Field | Seen |
    |---|---|---|
    | 1 | Lua table (E7), the item's mod data | 1,536 |
    | 2 | activated (no data) | 0 |
    | 4 | i16 repair count | 0 |
    | 8 | string custom name | 911 |
    | 16 | i32 length n, n bytes of opaque item data (maps, notes) | 0 |
    | 32 | i32 count c, c x i16 registry ids of extra items | 0 |
    | 64 | custom name flag (no data) | 2 |
    | 128 | f32 custom weight | 150 |
    | 256 | i32 key id | 0 |
    | 1024 | i32 remote control id, i32 remote range | 0 |
    | 2048 | 3 x u8 colour (red, green, blue) | 191 |
    | 4096 | string worker name | 0 |
    | 8192 | f32 wet cooldown | 6,098 (every item) |
    | 16384 | favourite (no data) | 1 |
    | 32768 | string stash map | 0 |
    | 65536 | infected (no data) | 0 |
    | 131072 | i32 loaded ammo count | 0 |
    | 262144 | i32 attached slot | 0 |
    | 524288 | string attached slot type | 0 |
    | 1048576 | string attached-to model | 0 |
    | 2097152 | i32 max capacity | 7 |
    | 4194304 | i16 recorded media index | 98 |
    | 8388608 | legacy (versions before 232 only): i32 world rotation | 0 |
    | 16777216 | f32 world scale | 1 |
    | 33554432 | initialised (no data) | 6,098 (every item) |
    | 67108864 | entity block (E8), component data | 757 |
    | 134217728 | animal tracks record (not specified) | 0 |
    | 268435456 | string texture name (when the icon differs from the script's) | 0 |
    | 536870912 | i32 model index | 324 |
    | 1073741824 | 3 x f32 world rotation (x, y, z) (version 232 and later) | 152 |

    Bit 512 carries no field; bit 8388608 is used only by files older than version 232. The "Seen" column counts stored items of the golden worlds
    (6,098); a field with 0 is source only.
I5. **Item kinds and their extras.** Kind = the item script's `ItemType`. After the common part (I4, I4b) come the extras of the kind:

    | Kind (ItemType) | Items in stock | Extras |
    |---|---|---|
    | normal, drainable, weaponpart | 1,097 + 150 + 11 | none |
    | food | 722 | I6 |
    | clothing | 1,395 | I7 |
    | alarmclockclothing | 16 | I7, then I8 |
    | weapon | 409 | I9 |
    | container (bag) | 308 | i32 inner container id, i32 weight reduction, then a container record I1 (the contents) |
    | literature | 559 | I12 |
    | key | 6 | i32 key id, i8 number of keys |
    | moveable | 383 | string world sprite, b is-light, and if light: b uses battery, b has battery, b has bulb + string bulb item, 5 x f32 (power, delta, red, green, blue) |
    | radio | 17 | the moveable extras, then u8 has device and, if set, the device record I11 |
    | alarmclock | 2 | I8 |
    | map | 15 | not specified (map id string and symbols record); kept as the `tail` of the item |
    | animal | 1 | not specified; kept as the `tail` |

    Items by kind in the golden worlds: normal 2,180; literature 1,257; food 853; drainable 541; weapon 524; clothing 504; container 133;
    key 45; radio 20; alarm clock clothing 17; alarm clock 10; moveable 9; weapon part 3; map 2 (6,098 in all; 6,096 decode completely).
    The 5,092-entry kind table comes from the item scripts; derive it with the oracle item dump (`tools/save/item_kinds.py`).
I6. **Food extras**: f32 age (hours), f32 last aged; u8 header F (bit 1 four f32: calories, proteins, lipids, carbohydrates; bit 2 f32 hunger
    change; bit 4 f32 base hunger; bit 8 f32 unhappy change; bit 16 f32 boredom change; bit 32 f32 thirst change; bit 64 second-level word); u32
    second-level word G: 1 f32 heat; 2 i32 last cook minute; 4 f32 cooking time; no data: 8 cooked, 16 burnt, 32 cookable, 64 dangerous when uncooked;
    128 i8 poison detection level; 256 i8 count + that many strings (spices); 512 i8 poison power; 1024 string chef; 2048 i32 off-age; 4096 i32
    off-age maximum; 8192 f32 pain reduction; 16384 i32 flu reduction; 32768 i32 food sickness change; no data: 65536 poison; 131072 i16 use for
    poison; 262144 f32 freezing time; no data: 524288 frozen; 1048576 f32 last frozen update; 2097152 f32 rotten time; 4194304 f32 compost time;
    no data: 8388608 cooked in microwave; 16777216 f32 fatigue change; 33554432 f32 endurance change; 67108864 i32 milk quantity + string milk
    type; 134217728 fertilised egg record (not specified: refused by `tools/save`); 268435456 f32 stress change. Source: 853 foods; bits seen are
    the ones the probe set (cooked, burnt, frozen, heat, cooking time and the nutrition and hunger fields) and those foods of the map carry.
I7. **Clothing extras**: u8 header (always written, may be 0): bit 1 string sprite name; 2 f32 dirtiness; 4 f32 blood level; 8 f32 wetness; 16 f32 last
    wetness update; 32 patches: i8 count, per patch i8 body part index then (u8 tailoring level, u8 fabric type, u8 scratch defence, u8 bite
    defence, u8 hole, i16 condition gain). Source: 504 clothing items round-trip; patches never occurred (source only).
I8. **Alarm clock extras**: i32 alarm hour, i32 alarm minutes, u8 alarm set, f32 ring-since, i32 force-do-not-ring. Source: 27 items.
I9. **Weapon extras**: always a u32 word W (never skipped): 1 f32 max range; 2 f32 min range (ranged); 4 i32 clip size; 8 f32 minimum damage;
    16 f32 maximum damage; 32 i32 recoil delay; 64 i32 aiming time; 128 i32 reload time; 256 i32 hit chance; 512 f32 minimum angle; 1024 attachments:
    i8 count then that many **unsized item bodies** (the weapon-part items, I4 form without the length prefix, ending exactly where the next
    field starts) ; 2048 string fire mode; 4096 f32 cyclic rate multiplier; 65536 i32 explosion timer; 131072 f32 maximum angle; 262144 f32 blood level; no
    data: 524288 magazine inserted, 1048576 round chambered, 2097152 jammed; 4194304 string weapon sprite; 8388608 f32 minimum sight range; 16777216 f32
    maximum sight range. Source: 524 weapons incl. one with a scope attached (the probe's rifle: W 0x01000FF9 = bits 1, 8, 16, 32, 64, 128, 256,
    512, 1024, 2048 and max sight).
I10. **Visual record** (item, character body parts): u8 flags (1 tint, 2 base texture, 4 texture choice, 8 hue, 16 decal); string full type; string
    alternate model; string clothing item name; if bit 1: 3 x u8 tint; bit 2: i8 base texture; bit 4: i8 texture choice; bit 8: f32 hue; bit 16: string
    decal; then six arrays, each u8 count n then n x i8 (blood, dirt, holes, basic patches, denim patches, leather patches), in that order.
    Source: 504 clothing items.
I11. **Device record** (radios, televisions and the radio item; vehicle radios): string name, b two-way, i32 transmit range, i32 mic range, b mic muted, f32
    base volume range, f32 volume, b portable, b television, b high tier, b turned on, i32 channel, i32 minimum channel, i32 maximum channel, b battery
    powered, b has battery, f32 power, f32 use delta, i32 headphone type, b has presets (+ i32 maximum presets, i32 count, per preset string name + i32
    frequency), i16 media index, i8 media type, b has media item (+ string), b no transmit. Source: 20 radio items and 56 radios and televisions (13 + 43) in the golden worlds.
I12. **Literature extras**: u16 word (always written): bit 1 pages follow, with bit 2 as i16, bit 4 as i32, neither as i8 (the size class applies to the
    already-read count too); bit 8 already-read pages (same width); bit 16 can be written on (no data); bit 32 i32 count + that many strings (custom
    page texts); bit 64 string locked-by; bit 128 i16 count + that many strings (learned recipes). Source: 1,257 items; the probe's book with 10 pages read.
I13. **Order inside a container.** Groups appear **by item type in the order the types first occur in the container**, and inside a type in the
    container's item order. This is not necessarily the container's own order (it merges items of equal type that sit apart). Measured: in 914 of 914
    golden containers every item type forms one contiguous run of groups (the probe added one apple, then two more apples, then other types, and the
    three apples came back as one run). The reverse (what the game does with equal types that are not neighbours) is source only.
I14. **Network use.** The same bytes travel in packets: **type 125 (add items to container)**: the container reference of `packets-second-set.md` I1, then a
    **u16 group count and the groups** of I2 (no type string, no flags, no capacity), ending exactly at the packet end. **Type 129 (add item to map)**:
    an object body of class 6 (C10 in `chunk-files.md`: u8 1, u8 6, then the floor-item body) followed by an 18-byte trailer: i32 x, i32 y, i32 z, i32 index of
    the object in the square's list, u8, u8 (both 0 or 1). Source: 635 of 635 type 125 packets decode to the packet end (2,562 items) and 155 of 155
    type 129 packets decode to a floor item plus exactly 18 bytes, in the captures cap10, cap11, cap12 and botdev1 with the registry of a golden world
    (the registry ids are identical in every world of the same install). The meaning of the last two trailer bytes is not known (values seen: (0,1) and (1,0)).
    **Types 131, 136, 137 and 205** carry no item record in any observed body (131 holds a corpse, which is a moving-object record, C12; 136, 137 and 205
    are short records of 26, 9 and 22 bytes after the envelope in the captures): they are not item formats and stay open in `packets-second-set.md`. **Type 19 (equip)** with an item in hand carries a sized item (I2) after its status byte, i.e. `status u8; if status = 1:
    i32 length, item body`; unverified.

## Quirks

- Every item of the golden worlds carries two bits with no information: wet cooldown (8192, value 0 in the world) and "initialised" (33554432). A writer
  must set both to be byte-identical to the stock.
- The group order (I13) and identical-item grouping (I3) mean the stock game rewrites containers in a different order than the one the player sees.

## Ranges and edge cases

- An item body has no maximum below the 32-bit length; the reader of the stock game refuses a total of more than 64 MiB of expanded items in one container.
- An item whose registry id is unknown to the world's dictionary (removed mod) is skipped by the reader of the stock game: it uses the length prefix to jump
  past the body and leaves the item out. A group of such items still has its n - 1 trailing ids. Our reader must keep the bytes (V3) instead.
- An obsolete item (script flag) is dropped when loaded (floor items and containers).

## Lua-visible API

`InventoryItem` getters/setters named in the probes: `getAge`, `setAge`, `setCooked`, `setHungChange`, `setCalories`, `setFrozen`, `setHeat`,
`setCondition`, `setKeyId`, `setName`, `setFavorite`, `getModData`, `setAlreadyReadPages`, `attachWeaponPart`, `getInventory`; container: `AddItem`,
`getItems`. No new names.

## Harness

`tests/oracle/save/check_save.py`: all 6,098 stored item bodies of the golden worlds (6,096 fully decoded, 2 map items kept as tails) re-encode identically;
meaning checks for key id, custom name, mod data with nested table, attached scope; packets 125 and 129 from four captures (above).
