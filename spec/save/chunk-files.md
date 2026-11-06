# Map chunk files: the squares and objects a world saves

Ledger ids: save.chunks.container.001, save.chunks.squares.001, save.chunks.objects.001, save.chunks.erosion.001          Tier: exact
Pinned build: 42.22 (build 26221929), save version 251. Encodings: [primitives](primitives.md) (E1 to E12). Provenance:
`spec/PROVENANCE.md`, entry "spec/save/chunk-files.md". Reference codec and checker: `tools/save/chunkfile.py`,
`tests/oracle/save/check_save.py`.

## Behaviour

A world saves each map chunk it has loaded as one file `map/<cx>/<cy>.bin` in the world folder (`layout.md`), where `cx` and
`cy` are the chunk coordinates (square coordinate divided by 8, rounded down; for example the squares x 10808 to 10815 are in
column 1351). A chunk is 8 by 8 squares and any number of levels; the file holds, for each square that exists, its
natural-ground state, its objects in drawing order, its dead bodies, its mod data, and then a few chunk-wide lists. The
same bytes (without the 17-byte head) are what the server sends to a client in the chunk packet (type 40, inflated).

The same layout is used by the dedicated server and by the single-player/client game; the differences are three fields
(the "seen" byte of a square, the chunk's vehicle list and the loot-respawn hour) that the file keeps in all cases but
fills differently (C13, C19). Single-player and hosted saves were **not** measured (no client run; see `spec/QUESTIONS.md`
save.layout.sp.001).

## Inputs

The world's dictionary (item registry ids, object name ids, sprite name ids; `world-dictionary.md`) is needed to resolve names
and item types, but **not** to parse the file: every id is a plain integer and every optional string is length-prefixed.

## Rules

### Head and framing

C1. The file is one record, no padding after it:

    | Offset | Size | Field | Notes |
    |---|---|---|---|
    | 0 | u8 | debug flag | 0 in every golden file; 1 would make squares and objects carry extra length and marker fields (not specified, never produced by a release run) |
    | 1 | i32 | save version | 251 (primitives V1) |
    | 5 | i32 | total file length | equals the file size (checked on 1,344 of 1,344 files) |
    | 9 | i64 | CRC-32 | of bytes 17 to the end, upper 32 bits 0 (E12) |
    | 17 | u8 | blending done (full) | 0/1 |
    | 18 | u8 | blending modified | low 4 bits, one per side; 0x0F = all |
    | 19 | u8 | blending done (partial) | 0/1 |
    | then | 4 x i8 | blending depth | only if "blending modified" is not 0x0F and "blending done (partial)" is 1 |
    | then | u8 | attachments done (full) | 0/1 |
    | then | u8 | attachments state | low 5 bits |
    | then | i16 | partial attachment count n | |
    | then | n x (i32 x, i32 y, i32 z) | partially attached squares | |
    | then | i32 | highest level | the writer replaces it with the highest level that has a square |
    | then | i32 | lowest level | likewise; levels run from -1 (basements) upward; seen: lowest -1 or 0, highest 0 to 4 |
    | then | i32 | floor blood splat count m | at most 1,000 (the writer keeps the newest 1,000) |
    | then | m x 9 bytes | floor blood splats | u8 x, u8 y, u8 z (each position times 255 / 8), i8 type, f32 world age (hours), i8 index |

    Source: 1,344 golden files. Seen: blending done (full) 0 and (partial) 0 except one file; blending modified 15 (1,099 files), 11, 7, 14, 13, 10, 9,
    6, 5; attachments done (full) 1 with state 31 in 1,339 files, 0 / 0 with 1 or 2 partial squares in 4 files; floor blood splats 0 in 1,342 files, 1 and 5 in one each.
    These fields are the world-generation blending and attachment state.
C2. After the splats come **64 square columns**, for `x` from 0 to 7 (outer loop) and `y` from 0 to 7 (inner loop): that is
    column-major in x, not in y. Each column starts with an i64 **level mask**: bit `32 + z` is set when the square at level
    `z` is saved (so level 0 is bit 32, level -1 is bit 31). For each set bit, in ascending `z` from the lowest level to the
    highest, one square record (C3) follows. A square that does not exist (no tile) is not saved; a column whose mask is 0 is possible
    but did not occur (86,016 columns in 1,344 files, every one with at least one square). Source: 95,344 squares in 1,344 files.
C13. The writer sets the square's trailing "seen" byte (C3 last field) from the squares the local player has seen only when it
    is not a dedicated server; a dedicated server writes 0 (seen in every golden file, which are server files). Our server must
    write 0; our single-player writer fills bits 0 to 3 (one per player index).

### Square record (C3 to C6)

C3. A square record is, in order:

    1. **Natural-ground state** (C14, 1 byte when the square has none, otherwise the record of C14).
    2. **Header flag byte H** (u8): bit 1 objects present; bits 2, 4, 8 select the object count (see C4); bit 16 "overlay
       done" (no data); bit 32 "has roof" (no data); bit 64 "extra block present".
    3. If bit 1: the object count when bit 8 is set (u16, any count of 4 or more), then that many **object records** (C7).
       Count rule: bit 2 means exactly 2 objects, bit 4 exactly 3, bit 8 means "4 or more, count follows", none of the three
       means exactly 1. Max seen: 8 objects on one square; every saved square had at least one object.
    4. If bit 64: **extra flag byte X** (u8) and the fields it selects, in bit order: bit 1 dead bodies (u16 count, then that
       many corpse records, C12); bit 2 a Lua table (E7, the square's mod data); bit 4 burnt out (no data); bit 8 trap
       position (three i32); bit 16 sheet rope (no data). If X would be 0 the byte is omitted and bit 64 of H is clear.
    5. **Seen byte** (u8, C13).

    The file order is: ground state, H, [count], objects, [X and its fields], seen byte (H is a placeholder the writer patches
    after the rest is known). Source: 95,344 squares re-encode identically.
C4. Square header bit usage in the golden files (95,344 squares): bit 1 (objects) 95,344; bit 2 (two objects) 42,079; bit 4 (three) 4,819;
    bit 8 (four or more) 1,882; bit 16 (overlay done) 95,344; bit 32 (roof) 7,411; bit 64 (extra block) 2 (both carry mod data, the
    probe's `squareTag`); extra bits 4, 8 and 16 never occurred. Dead bodies on a square: none in the first three golden worlds (a fresh world has none);
    the corpse probes (2026-11-05) produced 97 bodies on 95 squares, layout in C12 and `corpses.md`.
C14. **Natural-ground (erosion) state of a square.** First byte F:
    - F = 0: nothing more (the square is not erosion-initialised; typical for floors inside buildings and for the level above the ground).
    - bit 1 set: i8 noise value, i8 soil class, i8 magic number (the three position-derived values of `spec/data/erosion.md`), then
      the region records: count is 1, 2, 3 or 4 when bit 4, 8, 16 or 32 is set; when bit 64 is set a u8 count follows (5 or more);
      none of those bits means no regions. Bit 2 means "do nothing" (the square never gets erosion objects).
    - **Region record**: u8 region, u8 category, u8 season shown, u8 flags (bit 1 do nothing, bit 2 has spawned, bit 4 bloom shown;
      stage bits 8, 16, 32, 64 mean stage 1 to 4, bit 128 means a u8 stage follows for stage 5 or more), then fields by
      (region, category): (0,0) trees and (0,1) bushes: u8 game object, u8 max stage, i16 spawn time; (0,2) plants: u8 game
      object, i16 spawn time; (0,3) ground cover: u8 game object, u8 max stage, i16 spawn time, u8 "not grass"; (1,0) street
      cracks: u8 game object, u8 max stage, i16 spawn time, i32 current id, u8 "has grass"; (2,0) wall vines: u8 game object,
      u8 max stage, i16 spawn time, i32 current id, u8 has-top, and if set u8 game object, i16 spawn time, i32 current id;
      (2,1) wall cracks: u8 game object, i16 spawn time, i32 current id, f32 alpha, u8 has-top, and if set the same four
      fields for the top; (3,0) flower bed: u8 game object. Any other (region, category) is an error.
    Source: 95,344 squares; categories seen: ground cover 26,330, bushes 4,351, trees 3,058, plants 1,774, street cracks
    1,703, wall vines 1,212, wall cracks 355, flower beds 17; all other combinations absent. Meaning of the fields:
    `spec/data/erosion.md`.

### Objects (C7 to C11)

C7. **Object record** = u8 square-object flags (bit 2 "also in the square's special-object list", bit 4 "also in the square's
    world-item list"; no other bit is used: 153,572 of 153,572), then an **object body** (C8). The two list bits describe
    membership in the square's special and world-item lists; every other object is only in the main list. The main list order is
    the drawing order and is saved as it is.
C8. **Object body**: u8 "serialise" (1 in every object of a server file; an object that does not serialise is written as this one byte 0, see `corpses.md` O4), u8 **class
    id** (table C9), then the class-specific body. Two classes (world item, barricade) have their own body (C10, C11); every
    other class starts with the **common object part** (C9a) and then adds its **extras** (table C9b).
C9. Class ids. "Observed" is the count in the first three golden worlds (s1, s2, s2a); "probes" is the count added by the corpse and object probes
    (worlds s3 to s6, `corpses.md`); "source" would mean not seen. All 31 ids below now have examples:

    | Id | Kind | Observed | Probes | Id | Kind | Observed | Probes |
    |---|---|---|---|---|---|---|---|
    | 0 | plain tile object (floors, walls, furniture without state) | 149,168 | 252,380 | 22 | generator | 3 | 0 |
    | 6 | item lying on the floor | 152 | 462 | 23 | compost bin | 5 | 5 |
    | 7 | jukebox | none | 1 | 24 | mannequin (`corpses.md` M1) | none | 50 |
    | 8 | curtain | 336 | 752 | 26 | window | 535 | 1,043 |
    | 9 | radio | 13 | 21 | 27 | barricade | 3 | 24 |
    | 10 | television | 43 | 99 | 28 | tree | 1,562 | 841 |
    | 12 | barbecue | 19 | 35 | 29 | light switch | 744 | 1,525 |
    | 13 | clothes dryer | 7 | 9 | 32 | fire | none | 2 |
    | 14 | clothes washer | 10 | 17 | 34 | combined washer-dryer | 5 | 47 |
    | 15 | fireplace | 5 | 12 | 35 | stacked washer-dryer | none | 1 |
    | 16 | stove | 85 | 148 | 37 | feeding trough | 11 | 18 |
    | 17 | door | 414 | 832 | 38 | animal hutch | 12 | 6 |
    | 18 | player-built object ("thumpable": walls, doors, containers, floors) | 18 | 281 | 39 | animal track (`corpses.md` O2) | none | 1 |
    | 19 | trap | none | 1 | 40 | butcher hook (`corpses.md` O2) | none | 1 |
    | 20 | broken glass | none | 7 | 41 | window frame | 422 | 976 |
    | 21 | car battery charger | none | 1 | | | | |

    Id 25 is unused. Ids 1 to 5 (player, survivor, zombie, pushable, wheelie bin), 30 (zombie giblets), 31 (thrown bottle), 33 (vehicle) and 36
    (animal) are moving objects: a vehicle is stored in `vehicles.db`, zombies in the population files, animals in their own files; none is in
    a square's object list. Id 11 (dead body) is written only through the square's body list (C12), never as an object of the main list. An
    object class id not in the table is an error. Plain tile objects (id 0) are 97 percent of all objects; trees and light switches are the next
    biggest groups. The "probes" counts are the census of the 8 golden worlds minus the first three; the total is in `corpses.md` O1.
C9a. **Common object part**, in file order:

    | Field | Type | Notes |
    |---|---|---|
    | sprite | i32 | E9 |
    | header H1 | u8 | bit 1 attached sprites; bit 2 "exactly one attached sprite" (then no count byte); bit 4 names; bit 8 custom colour; bit 16 "do not sync" (no data); bit 32 outline on mouseover (no data); bit 64 second-level word |
    | attached sprites | if bit 1: u8 count unless bit 2 (then 1); per sprite: i32 sprite id, u8 flags (bit 2 offset and tint follow, bit 4 flipped, bit 8 copy target alpha, bit 16 alpha follows), if bit 2: 3 x f32 offset, 3 x u8 tint; if bit 16: f32 alpha | |
    | names | if bit 4: u8 name flags; if flag 4: i8 object-name id; if flag 8: string; if flag 16: i32 sprite-name id; if flag 32: string (flag 2: the name is "Grass", no data). Ids are in the dictionary | |
    | custom colour | if bit 8: 3 x u8 | |
    | second-level word W | if bit 64: u16 | bit 1 wall blood splats; 2 containers; 4 mod data; 8 special tooltip (no data); 16 key id; 32 uses external water (no data); 64 sheet rope; 128 render y offset; 256 overlay sprite; 512 (with 256) overlay sprite is a string; 1024 overlay colour; 2048 moved thumpable (no data); 4096 entity block; 8192 sprite model name |
    | W fields | in bit order | bit 1: u8 count (at most 32), then that many (f32 world age, i32 sprite id); bit 2: u8 container count, then that many container records (`item-records.md` I8); bit 4: Lua table (E7); bit 16: i32; bit 64: f32; bit 128: f32; bit 256: i32 sprite-name id or, with 512, a string; bit 1024: 4 x u8; bit 4096: entity block (E8); bit 8192: string |

    Source: 153,417 objects in the golden files. Header bits seen: 1 (33,383), 2 (25,795), 4 (33,008), 16 (32,744), 32 (2,404), 64 (6,550);
    bit 8 (custom colour) never. Second-level bits seen: 2 containers (1,686), 4 mod data (229), 8 special tooltip (237), 16 key id (71),
    128 render offset (263), 256 overlay sprite (287), 4096 entity block (4,584); bits 1, 32, 64, 512, 1024, 2048 and 8192 never. The
    fields of the unseen bits are source only.
C9b. **Extras by class**, after the common part (all numbers big-endian; "b" is one byte, 0 or 1):

    | Class | Extras |
    |---|---|
    | 0 plain, 7 jukebox, 20 broken glass | none |
    | 8 curtain | b open, b north, i32 health, i32 barricade strength, i32 other-state sprite id |
    | 9 radio, 10 television | b has device; device record (`item-records.md` I11) |
    | 12 barbecue | b has propane tank, i32 fuel minutes, b lit, f32 last update, i32 minutes since extinguished, b has sprite + i32 sprite (normal), b has sprite + i32 sprite (no tank) |
    | 13 clothes dryer | b activated |
    | 14 clothes washer | b activated, f32 last update |
    | 15 fireplace | i32 fuel minutes, b lit, f32 last update, i32 minutes since extinguished |
    | 16 stove | b activated, i32 seconds timer, f32 max temperature, b first turn-on, b broken |
    | 17 door | b open, b locked, b north, i32 health, i32 max health, i32 closed sprite, i32 open sprite, i32 key id, b locked by key, u8 curtain (bit 1 has curtain, 2 curtain open, 4 curtain inside) |
    | 18 player-built | an i64 flag word (bit 1 open, 2 locked, 4 north, 8 max health i32, 16 health i32, 32 closed sprite i32, 64 open sprite i32, 128 thump damage i32; no data: 512 door, 1024 door frame, 2048 corner, 4096 stairs, 8192 container, 16384 floor, 32768 can barricade, 65536 passable, 131072 dismantlable, 262144 can plaster, 524288 paintable; 1048576 cross speed f32; 2097152 Lua table; 4194304 Lua table (mod data); no data: 8388608 blocks the square, 16777216 thumpable, 33554432 hoppable; 67108864 light life i32; 134217728 light radius i32; 268435456 light x i32; 536870912 light y i32; 1073741824 light fuel item (i16 registry id); 2^31 life delta f32; 2^32 life left f32; 2^33 key id i32; no data: 2^34 locked by key, 2^35 locked by padlock, 2^36 can padlock; 2^37 code i32; 2^38 thump sound string; 2^39 last update hours f32; no data: 2^40 has fuel, 2^41 light on; 2^42 build materials Lua table). The flag word is present in every saved record, 0 if nothing is set. |
    | 19 trap | 6 x i32 (sensor range, fire chance, fire energy, fire range, explosion power, explosion range), i32 explosion duration, f32 explosion start, 3 x i32 (smoke range, noise range, noise duration), f32 noise start, f32 extra damage, i32 remote id, i32 timer, string countdown sound, string explosion sound, b has item, if set a sized item (`item-records.md` I2) |
    | 21 charger | b has item (+ sized item), b has battery (+ sized item), b activated, f32 last update, f32 charge rate |
    | 22 generator | b connected, b activated, f32 fuel, i32 condition, i32 last hour |
    | 23 compost bin | f32 compost, f32 last updated, i32 health, i32 max health |
    | 26 window | b open, b north, i32 health, b locked, b perma-locked, b destroyed, b glass removed, then four (b present, i32 sprite) for open, closed, smashed, glass-removed, then i32 max health |
    | 28 tree | i8 log yield, i8 damage divided by 10 |
    | 29 light switch | b lights its room, i64 room id, b on, b can be modified, if modified: b uses battery, b has battery, b has bulb + string bulb item if so, 5 x f32 (power, delta, red, green, blue); then i64 last minute stamp, i32 bulb burn minutes |
    | 32 fire | 9 x i32 (life, spread delay, life stage minus 1, stage timer, stage duration, energy, flame particles, spread timer, age), b permanent, u8 light radius, b smoke, i64 wall-clock time |
    | 34 combined washer-dryer | u8 which is active (0 washer, 1 dryer), washer record (as class 14), dryer record (as class 13) |
    | 35 stacked washer-dryer | washer record, dryer record |
    | 37 feeding trough | i32 type count, per type (string, f32 amount), f32 water, b linked, if linked (i32 x, i32 y), b north |
    | 38 hutch | 3 x i32 linked position; if linked x and y are both above 0 the record ends (second half of a two-square hutch); otherwise string sprite name, b open, b egg door open, 3 x i32 saved position, i32 length L, L bytes (u8 count, then animal records, `animals.md` A1), f32 hutch dirt, f32 nest dirt, u8 nest box count, per box: u8 egg count, that many sized items, b has animal (+ animal record without its serialise byte and class id, `animals.md` A2) |
    | 41 window frame | b north |

    Classes 7, 19, 20, 21, 32, 35 had no example in the first golden worlds: their fields in the table were written from the reader, and the
    probes of 2026-11-05 (`corpses.md` O1) made one or more of each, which decode and re-encode identically. Class 24 (mannequin), 39 (animal
    track) and 40 (butcher hook) are in `corpses.md` M1 and O2. Hutch animal records are decoded since 2026-11-05 (`animals.md`); the entity block payloads are the only part of an object
    that `tools/save` keeps as bytes.
C10. **Floor item** (class 6) body: 5 x f32 (x, y, z offset inside the square, then two display offsets), a **sized item** (`item-records.md`
    I2), f64 drop time (world hours), u8 flags (bit 1 ignore the removal sandbox rule, bit 2 entity block follows (E8), bit 4
    extended placement). Note there is no common part and no sprite id: the sprite is made from the item. Source: 152
    floor items (flags 0 in the golden files; 4 and 2 never).
C11. **Barricade** (class 27) body: u8 direction index (0 to 7 in the order N, NW, W, SW, S, SE, E, NE), u8 plank count (the writer always
    writes 4), that many i16 plank healths (1,000 = new, 0 = missing), i16 metal plate health, i16 metal bar health. No common part,
    no sprite id. Source: 3 barricades; the probe put one plank on a window (planks 1000, 0, 0, 0).
C12. **Dead body** (square body list, extra bit 1 of the square): u16 count, then per body a record of 249 to 1,556 bytes (zombie bodies average 425, player bodies 727, animal bodies 1,376 because of the
    gene list): the moving-object head (u8 serialise = 1, u8 class id 11, two display offsets, x, y, z, i32 direction, mod-data flag and table),
    then sex, zombie, animal flags, the 3-byte object id, the server flag, outfit id, the survivor description and the visual, the container with the
    worn and attached item indices, death and reanimate times, fall flags, skeleton, angle, rot stages, textures, crawling, fake dead and the ragdoll
    bones. The complete table, the animal additions and the measured values are in [corpses](corpses.md) K1 to K9 (97 bodies round-trip, among
    them zombies, players and animals). An earlier version of this rule described the object id as 8 bytes: it is an i16 and a type byte
    (value 4).

### Chunk tail

C15. After the 64 columns: the **chunk erosion state**: u8 initialised and, if 1: i32 tick stamp, i32 epoch, f32 moisture, f32 minerals,
     u8 soil. Source: 1,344 files (the stock server wrote `01` in all of them).
C16. Then i16 generator count g and g x (i32 x, i32 y, i8 z): the generators whose area of effect touches this chunk. Seen: 0 in all 1,344 files (the probe's generator was placed 100 ticks before the save and did not register).
C17. Then i16 vehicle count. **A server writes 0** (vehicles go to `vehicles.db`); a non-zero count is an error in `tools/save`.
C18. Then i32 **loot respawn hour**: -1 if the sandbox option for loot respawn is off, otherwise the world hour at which the chunk's containers
     were last respawned plus the period (7 + n times the period); -1 in all 1,344 golden files (the option is off in the oracle world).
C19. Then i16 spawned-room count k and k x i64 room ids (cell-based room ids, `spec/data/map-files.md` R1): rooms of this chunk whose
     containers already got their loot. Seen: 0 in 1,343 chunks and 1 in one (loot is generated when a building's container is first opened or a player enters the building, so most chunks of a fresh world have none). The file ends here; any extra byte is an error.

## Ranges and edge cases

- A chunk file is written only for chunks that were loaded in the running world; after a run in which no player connected there are
  no chunk files at all and the `map/<cx>/` directories can exist empty (seen in the first golden runs). With one connected bot the
  stock server wrote 576 chunk files (13 x 13 chunks around the bot plus the spawn-region area) in 28 seconds of wall time.
- File sizes 1,554 to 16,158 bytes in the golden files; the writer buffers at least 64 KiB, so there is no format limit below
  2 GiB, but the 16-bit counts (partial attachments, generators, spawned rooms, bodies) cap those lists at 32,767.
- A square with only dead bodies (and no objects) has header bit 1 clear and bit 64 set; the extra block carries the bodies.
- Item order inside containers is by item type group (`item-records.md` I6), so two saves of the same world can differ in bytes when a
  container's item order differs even if the contents are equal.
- The CRC and the length are derived values: when our writer builds a file it computes them last (`tools/save/chunkfile.py`).

## Randomness

None. The file is a deterministic function of the loaded chunk (mod-data and dictionary entry order are hash orders, E7).

## Lua-visible API

None directly. Everything here is state that Lua sees through objects: `getObjectName`, `getSprite`, `getContainer`,
`getModData`, `getKeyId`, `isLocked`, `getFuel`, `getCondition`, and the item getters of `item-records.md`.

## Harness

`tests/oracle/save/check_save.py`: 4,416 of 4,416 chunk files from ten stock-server worlds (3,648 in the first eight) (probes `s1_basic`, `s2_items`, `s3_corpses`,
`s4_corpses_more`, `s5_objects`, `s5b_objects`, `s6_empty`) decode and re-encode to identical bytes; six meaning checks on the objects the first
probe placed (door key and lock, generator fuel and condition, build-object health and mod data, rifle attachment, key id, custom item name with
nested mod data), 16 checks on the 97 bodies, 6 on the 50 mannequins, 9 on the new object classes, the boolean byte check (40,438 fields) and the
empty-block census (`corpses.md`). Open (not covered by any file seen): entity block payloads (E8), fertilised eggs, eggs in nest boxes, animal tracks
from a real track definition, ragdoll bones from a client, single-player saves.
