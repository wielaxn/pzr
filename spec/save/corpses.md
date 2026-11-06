# Dead bodies, mannequins, the object classes of a chunk file, empty optional blocks and boolean bytes

Ledger ids: save.corpse.001, save.mannequin.001, save.objects.classes.001, save.empty.blocks.001, save.bool.bytes.001          Tier: exact
Pinned build: 42.22 (build 26221929), save version 251. Encodings: [primitives](primitives.md) (E1 to E12). Parent layouts:
[chunk-files](chunk-files.md) (squares, objects), [item-records](item-records.md) (containers), [vehicles-players](vehicles-players.md) (survivor
description D6 and human visual D7). Provenance: `spec/PROVENANCE.md`, entry "spec/save/corpses.md". Reference codecs:
`tools/save/corpse.py`, `tools/save/chunkfile.py`; checker `tests/oracle/save/check_save.py`; probes `tests/oracle/save/probes/s3_corpses.lua`,
`s4_corpses_more.lua`, `s5_objects.lua`, `s5b_objects.lua`, `s6_empty.lua`.

## Behaviour

A square keeps a list of dead bodies next to its list of objects. The chunk file writes that list in the square's optional extra block
(`chunk-files.md` C3, extra bit 1): a u16 count, then one body record per body, in list order. The same bytes are what a client receives. A
body is a zombie that died, a dead player, or a dead animal; the record holds the body's look (a description and a visual), everything it
carried (one container, with the indices of what is worn or attached), when it died, and a few state flags. A mannequin is not a body: it is an
ordinary object of the square's object list (class 24) with a body-like record of its own (M1).

Before this work the Rust reader refused a whole chunk file for one body or one mannequin; with the layouts below a world with bodies loads and
rewrites byte for byte.

## Inputs

Bodies and mannequins were made on the stock dedicated server by probe scripts (Harness), saved on quit and read back. 97 bodies (54 zombie,
7 player, 36 animal; 30 animal types), 50 mannequins (30 scripts) and 8 object classes (7, 19, 20, 21, 32, 35, 39, 40) plus the mannequin class 24 that no earlier
golden world had. 2,304 new chunk files and the 1,344 earlier ones (3,648 in all) decode and re-encode to identical bytes.

## Rules

### Square body list (K1)

K1. Extra bit 1 of a square (`chunk-files.md` C3 step 4) is followed by a u16 body count n and n body records back to back; only dead bodies are
    ever written to this list (the writer skips every other kind of static moving object). Several bodies on one square are normal (3 seen).
    Bodies are in the order the square holds them. The body count and the bodies are in the file even when the square has no objects of its
    own (extra block present, header bit 1 clear). Source: 97 bodies in 2 golden worlds, 3 on one square; the "only bodies" rule is source only.

### Body record (K2)

K2. A body record, in file order (all numbers big-endian; "b" is one byte, 0 or 1):

    | Field | Type | Notes |
    |---|---|---|
    | serialise | u8 | 1 |
    | class id | u8 | 11 (the only value in a body list) |
    | display offsets | 2 x f32 | 0, 0 in all 97 |
    | x, y, z | 3 x f32 | the position in squares; x and y keep their fraction (10722.0, 10748.935), z 0 in all 97 |
    | direction | i32 | 0 to 7 in the order N, NW, W, SW, S, SE, E, NE; see K4 for its relation to the angle |
    | has mod data | b | if 1: a Lua table (E7) |
    | female | b | |
    | was zombie | b | 1 for a zombie body (including a reanimated player), 0 for players and animals |
    | is animal | b | if 1 the animal fields K6 follow here |
    | object id | i16 + u8 | the body's own id (a counter starting at 1 on the server, kept in `id_manager_data.bin`) and the id type, always 4 |
    | server flag | b | 1 in every body of a dedicated server (and of a client); a single-player writer stores 0 |
    | persistent outfit id | i32 | the zombie's outfit id; 0 for players and animals; one made zombie body also had 0 |
    | has description | b | if 1 the survivor description (D6): 1 for zombie bodies and player bodies, 0 for animals |
    | visual kind | u8 | 0 human visual (D7), 1 animal visual (K7) |
    | visual | | D7 or K7 |
    | has container | b | 1 in all 97 |
    | container id | i32 | -1 in all 97 (only if has container) |
    | container | | container record (item-records I1) |
    | worn count | u8 | at most 127 |
    | worn items | worn count x (string location, i16 index) | the location is a body-location name such as `base:tshirt`, `base:shoes`, `base:back`; the index is a position in the container's saved item order |
    | attached count | u8 | at most 127 |
    | attached items | attached count x (string location, i16 index) | locations such as `Belt Left`, `Knife Shoulder`; the index can be -1 when the attached item is not in the container |
    | death time | f32 | world age in hours when it died (2.0037 for a body made at the start of a fresh world; -8.0, -88.0 when a script set it) |
    | reanimate time | f32 | world age in hours at which it will stand up as a zombie; -1.0 for none |
    | flags | u8 | bit 1 fell on its front, bit 2 killed by a fall; no other bit |
    | skeleton | b | |
    | angle | f32 | radians, the facing at death |
    | zombie rot stage at death | u8 | 1 for a fresh zombie body; 255 for players and animals (a stage of -1 read as a byte) |
    | animal rot stage at death | u8 | 0 in all 97 except 1 (a script set 2) |
    | rotten texture | string | empty for human bodies; for animals the name of the rotting skin (`Cow_Rotting` style names, one per species group) |
    | skeleton icon | string | empty for human bodies; for animals an inventory icon name (`Item_Skeleton_Cow`) once the species has one |
    | crawling | b | |
    | fake dead | b | |
    | ragdoll | b | if 1: bone count i32 and the bones (K8) |

    Source: 97 bodies, every field decoded and re-encoded identically; the field list matches the reader (class E read, order confirmed by the
    bytes). The container of a human body is named `inventorymale` or `inventoryfemale` (by sex), has capacity 12 and looted 0, and its explored
    flag is 0 for zombie bodies (loot not yet generated) and 1 for player and animal bodies (54 zombie bodies explored 0; 7 player and 36 animal
    explored 1). An animal body's container is the same pair of names and always empty in the probes.
K3. **What is in a zombie body's container** is what the zombie carried and wore: the outfit's worn clothing (locations `base:tanktop`,
    `base:socks`, `base:shoes`, `base:pants_skinny`, `base:sweater`, `base:jacket`, and so on, 0 to 8 items) and anything a script added; worn
    pairs index into the container's saved order (item-records I6: items are grouped by type in order of first appearance, so a pair's index
    is a position in the written groups expanded, not in the Lua insertion order). A body can hold a bag with its own contents (the inner
    container is saved recursively inside the item). 54 zombie bodies, 7 player bodies decoded.
K4. **Direction and angle.** The direction index and the angle come from the same facing: angle 0 is E (6), 1.571 is S (4), -1.571 is N (0),
    +-3.142 is W (2), 0.785 is SE (5), 2.356 is SW (3), -0.785 is NE (7), -2.356 is NW (1). Every body in the golden worlds follows that
    table. When our engine writes a body it should write both from one facing. Source: 97 bodies.
K5. **Flags measured.** Bit 1 (fell on its front): set for crawler zombies and for a script's fall-on-front flag; bit 2 for the killed-by-fall
    flag; 3 for both. Crawling 1 together with flag 1 for crawlers. Fake dead 1 for a fake-dead zombie. Reanimate time 12.5 and death time 1.25
    came back as set. A made-up body (a body created by a script from a living zombie) keeps these exactly. Source: probes s3 and s4.

### Animal bodies (K6, K7)

K6. When "is animal" is 1 the following fields come right after it (before the object id), in this order:

    | Field | Type | Notes |
    |---|---|---|
    | animal type | string | `cow`, `bull`, `cowcalf`, `sow`, `boar`, `piglet`, `ewe`, `ram`, `lamb`, `hen`, `cockerel`, `chick`, `rabdoe`, `rabbuck`, `rabkitten`, `doe`, `buck`, `fawn`, `raccoonsow`, `raccoonboar`, `raccoonkit`, `rat`, `ratfemale`, `ratbaby`, `turkeyhen`, `gobblers`, `turkeypoult`, `mouse`, `mousefemale`, `mousepups` (the 30 types measured) |
    | animal size | f32 | 0.78 to 0.94 |
    | gene count | u8 | 12, 13, 14 or 16 in the 36 bodies |
    | genes | gene count x gene | i32 gene id, string name, allele 1, allele 2 |
    | disorder count | u8 | 0 in all 36 |
    | disorders | disorder count x string | |
    | custom name | string | the breed's display name (`Angus Cow`, `White-Tailed Buck (Wild)`) |
    | corpse item | string | empty in all 36 |
    | weight | f32 | kilograms of the carcass (235.18 for a cow, 0.026 for a chick) |
    | inventory icon | string | `Item_Chicken_HenBrown_Dead`, `Item_RabbitDead`, ... |
    | shadow | 3 x f32 | (0.2, 0.2, 0.15) small animals, (2.0, 3.0, 1.0) cattle |

    An **allele** is: string name, f32 current value, f32 true ratio, b dominant, string genetic disorder (empty in all seen). The gene names measured
    are `stress`, `strength`, `thirstresistance`, `aggressiveness`, `fertility`, `maxweight`, `resistance`, `lifeexpectancy`, `agetogrow`, `maxsize`,
    `meatratio`, `hungerresistance` (every animal), `maxmilk`, `milkinc` (20 bodies), `eggsize` (10), `woolinc`, `maxwool` (4), `eggclutch` (3).
    An animal body always has mod data (has mod data 1): the keys `AnimalType`, `AnimalBreed`, `parts`, `BloodQty`, `leather`, `head`, `meatRatio`,
    `isbaby`, `corpseSize`, `animalSize`, `corpseLength`, `animalTrailerSize`, `roadKill`, `deathAge`, `animalRotStage` (plus `MaxFeather` for birds).
    Source: 36 animal bodies of 30 types; the gene list is per species definition (data file, `spec/data`), not interpreted here.
K7. **Animal visual** (visual kind 1): string skin texture (`Cow_Black`, `chicken`, ...), i8 rot stage (0 fresh, 1, 2, 3 after about a quarter,
    half, three quarters of the corpse-removal time; the corpse-removal sandbox option divides into 4 stages for animals and 3 for zombies;
    measured with 240 hours: 88 hours gave 1, 168 gave 2, 228 gave 3). Source: 36 animal bodies; the stage rule from probe s4 (hens at 8, 88, 168, 228
    hours).
K8. **Ragdoll bones.** When "ragdoll" is 1: i32 bone count (0 to 256), then per bone an i32 index and 10 x f32 (position x y z, rotation x y z w,
    scale x y z). A dedicated server has no skeleton pose, so it writes ragdoll 1 with bone count 0 (measured: 2 bodies); a client or single-player
    writer can write a full set (source only, 44 bytes per bone). A reader refuses a count above 256.

### Zombie rot (K9)

K9. A zombie or player body's **human visual** carries a zombie rot stage (D7) that rises with the body's age: a body made at the start has stage 1
    (zombie) or -1 (player); bodies whose death time a script set 88, 168 and 228 hours back had stage 2, 3, 3 after the server's body update ran
    (corpse removal 240 hours). A body whose age reaches the removal time is deleted by the server (one body at 238 hours was gone from the saved
    file). The zombie-rot-stage-at-death field keeps the stage the body had when it died. Source: probe s4; the removal timing is the sandbox option
    `HoursForCorpseRemoval` (data file `SandboxVars`).

### Mannequins (M1)

M1. **Mannequin** (object class 24): the common object part (chunk-files C9a) and then:

    | Field | Type | Notes |
    |---|---|---|
    | direction index | u8 | 0 to 7 as K2; 5 (SE) for a freshly placed one; the script's N, NW, W, S, E and SE rotations came back as 0, 1, 2, 4, 6, 5 |
    | init | b | 1 in all 50 |
    | female | b | follows the sprite: sprite id 121921 is female, 121924 male |
    | zombie | b | 0 in all 50 |
    | skeleton | b | 0 in all 50 (the skeleton mannequin is a script with the skeleton skin, not this flag) |
    | script name | string | one of the 30 mannequin scripts: BloodFirst, Chunk, CommandoIan, CommandoJohn, FemaleBlack01 to 03, FemaleLeather, FemaleWhite01 to 03, Frogman, GrimeyRick, MaleBlack01 to 03, MaleLeather, MaleWhite01 to 03, MannequinScarecrow01 to 03, MannequinSkeleton01, MannequinSWAT, Setup, TheGeneral, UppermostFirearm, Walter, Wizard |
    | pose | string | `pose01`, `pose02` or `pose03` (fixed by the script) |
    | human visual | D7 | the skin texture is `M_Mannequin_White`, `M_Mannequin_Black`, `F_Mannequin_White`, `F_Mannequin_Black`, `Male_Scarecrow` or `Skeleton_Mannequin`; hair and beard models empty; body-visual count 0; zombie rot stage -1 |
    | has container | b | 1 in all 50 |
    | container id | i32 | -1 |
    | container | | container record (I1), type `mannequin`, whatever the mannequin wears or holds |
    | worn count | u8 | |
    | worn items | worn count x (string location, i16 index) | as K2; **no attached-item list follows** (unlike a body) |

    The container is *not* in the common part's container list (second-level bit 2 is clear in the common part); the mannequin's container sits only
    here. Worn items listed are the clothing from the script (0 to 10 items); an item the script did not wear (a hammer added by hand) stays in the
    container unworn. Source: 50 mannequins, 30 scripts, 3 worlds; every one round-trips. A script name that is not one of the 30 (the probes first tried names with a
    gender letter added) is ignored and the sprite's default script (`MaleWhite01` or `FemaleWhite01`) stays.

### Object classes in a chunk file (O1 to O4)

O1. **Classes a main object list can hold** (31 ids; id 25 is unused; ids 1 to 5, 11, 30, 31, 33 and 36 are O3): 0 plain object, 6 floor item, 7 jukebox, 8 curtain, 9 radio, 10
    television, 12 barbecue, 13 clothes dryer, 14 clothes washer, 15 fireplace, 16 stove, 17 door, 18 player-built object, 19 trap, 20 broken
    glass, 21 car battery charger, 22 generator, 23 compost bin, 24 mannequin (M1), 26 window, 27 barricade, 28 tree, 29 light switch, 32 fire,
    34 combined washer-dryer, 35 stacked washer-dryer, 37 feeding trough, 38 animal hutch, 39 **animal track**, 40 **butcher hook**, 41 window frame.
    All 31 now occur in the golden worlds. The classes that had no example before (7 jukebox, 19 trap, 20 broken glass, 21 charger, 32 fire,
    35 stacked washer-dryer) decode with the layouts of `chunk-files.md` C9b, which were written from the reader: the source-only rows are
    confirmed by the bytes (1 jukebox, 1 trap, 7 broken glass, 1 charger, 2 fires, 1 stacked washer-dryer, each re-encoded identically). The
    mannequin (24, 50), the animal track (39, 1) and the butcher hook (40, 1) are new in this build's spec. Counts in the 8 golden worlds
    (413,170 objects): 0: 401,548; 6: 614; 7: 1; 8: 1,088; 9: 34; 10: 142; 12: 54; 13: 16; 14: 27; 15: 17; 16: 233; 17: 1,246; 18: 299; 19: 1;
    20: 7; 21: 1; 22: 3; 23: 10; 24: 50; 26: 1,578; 27: 27; 28: 2,403; 29: 2,269; 32: 2; 34: 52; 35: 1; 37: 29; 38: 18; 39: 1; 40: 1; 41: 1,398.
    The writer decides the class id from the object's name; an object whose name is not in the table is written as class 0 (plain). The only
    Java-side object kinds with no own class are the abstract radio/television base, the sky box and the five that do not serialise (O4).
O2. **Animal track** (class 39): the common part, then string animal type, string track type, i32 x, i32 y, b has direction (if 1: i32 direction
    index), i64 time added (wall-clock milliseconds), b added to world. The one probe track had empty strings and 0 values (an object made by a
    script without a track definition); fields from real tracks are source only. **Butcher hook** (class 40): the common part only, no extras (1
    seen). A butcher hook is created by the map-object hook for the sprite `crafted_04_120`.
O3. **Classes that cannot be in a chunk file.** 1 player, 2 survivor, 3 zombie, 4 pushable, 5 wheelie bin, 30 zombie giblets, 31 thrown bottle,
    33 vehicle and 36 animal are moving objects: they live in the world's moving-object lists, not in a square's object list, and a square's
    body list only ever writes class 11. The server writes zombies to the population files, vehicles to `vehicles.db`, players to `players.db`,
    and live animals to the animal population files. If a reader meets one of these ids in a square (a damaged or foreign file) it must stop
    with an error naming the class and the byte offset: no layout of one is given for a square. The class ids a *mod* adds do not exist: the
    id table is closed (a mod's Lua cannot register an object class). Source: the writer's registry (class E read, ids and names);
    the oracle produced all 31 ids of O1 and found none of the ids of this paragraph in any square's object list.
O4. **An object that does not serialise** is written as the flag byte (chunk-files C7) followed by a single zero byte (serialise 0) and nothing
    more; the count in the square header includes it, and the reader skips it. Five kinds do not serialise (rain drop, rain splash, zombie
    head, blood drop, giblets); none is in a server file (0 of 413,170 objects), only a single-player or client writer could produce them
    (source only). This replaces the sentence in C8 that such an object "is not written at all". A reader that meets serialise 0 keeps the
    record as the two bytes. Our server never writes one.

### Optional blocks that are present but empty (Z1 to Z8)

Z1. **Object attached-sprite list** (common part, header bit 1): the writer sets bit 1 whenever the object has a list, even an empty one, and then
    writes a count byte 0 (bit 2 "exactly one" is set only when the size is exactly 1, and then no count byte). Measured: 3,619 objects in the golden
    worlds (3,619 of 413,170) have bit 1 with count 0. A reader must keep this distinct from "no list".
Z2. **Food spice list** (food second-level bit 256): present with count 0 after a script set the spices of a food to an empty list (1 seen, measured by
    probe s6). **Clothing patch table** (clothing second-level bit 32): present with count 0 after a patch was added and removed (1 seen).
Z3. **Wall blood splat list** (object second-level bit 1): written whenever the object has a list, count 0 included (source only: the list is
    emptied by the object's reset and never removed; no example in the golden worlds; our codec keeps present-but-empty apart from absent).
Z4. **Blocks that are never written empty** (the writer's condition is "not empty" or "count above 0"): object containers (second-level bit 2),
    object and item mod data (a Lua table with 0 entries is not written at that level; E7 nested tables can be empty), weapon attachments,
    literature custom pages, the item extra-item list; and the dictionary's overriding-mod list (the list is created on the first override).
    So for these a block with count 0 is invalid in a file from the stock writer; our reader may accept it, our writer must not produce it.
    Source: the writer's conditions (class E read); not contradicted by the golden worlds.
Z5. **Flag combinations the stock writer never writes** (source only, class E read; our codec does not test for them, the golden files
    contain none of them): two region-count bits of a natural-ground record (exactly one of bits 4, 8, 16, 32, 64 or none is set;
    the u8 count is written only with bit 64 and is always 5 or more); a region stage byte (flag 128) with a value below 5 (stages 1 to 4 have
    their own bits, stage 0 and negative stages have no bit); page-size bits of a literature item without a page count (the size bits 2 and 4
    are set only together with the page-count bit 1, with the sizes 127 to 32,766 pages and 32,767 or more).
Z6. **Square flags still without an example**: extra bits 4 (burnt out), 8 (trap position) and 16 (sheet rope) were not produced by any probe;
    extra bit 1 (bodies) now has 97 examples.

### Boolean bytes (B1)

B1. **Every boolean in a save file is written as the byte 0 or 1.** Measured: 40,438 boolean fields in the golden chunk files of the eight worlds s1 to s6 (47,107 when the worlds of probes s7 and s8 are added; door, window,
    stove, container, body, mannequin, track, animal and light-switch flags) have no other value. Source of the rule: every boolean-valued field in the writers
    of squares, objects, items, containers, visuals, vehicles, parts, bodies, mannequins and the erosion records is written as 1 or 0
    through a conditional (a text search of every byte write in the save routines of those records found each boolean written as a literal 1 or 0 or
    through `? 1 : 0`; no boolean is cast from an integer).
    Bytes that look boolean but are not: the light-bar light and siren modes of a vehicle (small integers), the active-washer byte of a combined
    washer-dryer (0 washer, 1 dryer) and every `flags` field. Older builds' files and files edited by hand could hold any
    non-zero byte; the reader of the game treats any non-zero byte as true. Rule for us: **read any non-zero byte as true, never write
    anything but 0 or 1**; a rewrite of a hand-edited file may therefore change such a byte, which is the one allowed deviation from byte-for-byte
    (the Rust reader that refuses a byte above 1 is stricter than the game; it may stay strict because the stock writer cannot produce one).
    A mod's Lua cannot write a raw byte into a chunk file.

## Ranges and edge cases

- A body whose character had no container is written with has-container 0 and nothing else of the container (source only; every body made in the
  probes had one).
- Worn and attached counts are at most 127 each (the writer fails above that).
- The writer builds the whole chunk file in memory first: a failing body (the probe once gave a made-up survivor a profession that is not in the registry and the
  description could not be written) makes the server skip the chunk file entirely (no file written, an error in the log), so a missing chunk file can
  mean a failed body.
- A square can hold bodies and no objects: the extra block (header bit 64) is then the only data after the natural-ground record.
- A body in a chunk that is later loaded keeps its id; ids are unique per world (`id_manager_data.bin` stores the last one).

## Randomness

Names, outfits and clothing of made bodies are random in the oracle; the layouts are not.

## Lua-visible API

`IsoDeadBody` (`getDescriptor`, `getHumanVisual`, `isFemale`, `isZombie`, `isAnimal`, `isSkeleton`, `isFakeDead`, `isCrawling`, `setFakeDead`,
`setCrawling`, `setReanimateTime`, `setDeathTime`, `getDeathTime`, `setFallOnFront`, `isFallOnFront`, `setKilledByFall`, `changeRotStage`,
`getContainer`, `getWornItems`, `getAttachedItems`, `getModData`, `Burn`, `setOnHook`), `IsoDeadBody.new`, `createRandomDeadBody`,
`IsoGridSquare:getStaticMovingObjects`, `IsoMannequin` (`new`, `setMannequinScriptName`, `getMannequinScriptName`, `getPose`, `rotate`, `isSkeleton`,
`isZombie`, `isFemale`), `IsoAnimalTrack.new`, `IsoButcherHook.new`, `addAnimal`, `addZombiesInOutfit`: names only.

## Harness

`tests/oracle/save/check_save.py` (census, corpse, mannequin and object-class checks, boolean byte check, empty-block census) over
`.local/golden/save/{s3,s4,s5,s5b,s6}/world`. Probes, run with `python3 tools/oracle/sim.py --script <probe> --id <id> --bot --keep-scratch --port <p> --sandbox Zombies=3 [--sandbox HoursForCorpseRemoval=240]`
and the scratch folder `Saves/Multiplayer/pzr_oracle` copied to `.local/golden/save/<name>/world`:

| Probe | World | What it made |
|---|---|---|
| `s3_corpses.lua` | s3 | 37 bodies: 16 outfits (zombies), 4 with items, crawler, a stack of 3 on one square, 2 player bodies with worn clothes and a bag, 3 random bodies |
| `s4_corpses_more.lua` | s4 (`HoursForCorpseRemoval=240`) | 60 bodies: fall flags, ragdoll, fake dead, crawler, reanimate and death time, ages 8 to 238 hours, mod data, angle, hook, hands, attached item, 31-item bag, blood and dirt, player bodies, 30 animal types, animal skeleton, 4 animal ages, 10 mannequins |
| `s5_objects.lua`, `s5b_objects.lua` | s5, s5b | jukebox, broken glass, trap, charger, fire, stacked and combined washer-dryer, butcher hook, animal track, radio, television, barbecue, compost bin, feeding trough, curtain; 30 mannequin scripts and 6 rotations |
| `s6_empty.lua` | s6 | food spice list set empty, clothing patch added and removed, object attached sprites removed |

How to get a zombie on the stock server (the earlier probe failed): the sandbox option `Zombies` must not be 6 (the runner's default for bot runs is 6 = none; with 6
`addZombiesInOutfit` returns an empty list, with 3 plus the population multipliers at 0 it returns the zombie); the call takes 13 arguments
`(x, y, z, count, outfit, femaleChance, crawler, fallOnFront, fakeDead, knockedDown, invulnerable, sitting, health)`. A zombie killed with `setHealth(0)` and
`Kill` stays in the zombie list with `isDead` true and no body appears in 60 server updates; the body is made with
`IsoDeadBody.new(zombie, false)` (the second argument is "was a corpse already", not "fall"), after which the zombie is removed with
`removeFromWorld` and `removeFromSquare`. Fall flags are set on the zombie before: `setFallOnFront`, `setKilledByFall`, `setRagdollFall`, `setFakeDead`,
`setCrawler`. A player body: `IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), x, y, 0)` then `IsoDeadBody.new(player, false)`. An animal body: `addAnimal(cell, x, y, 0, type,
breed)` (the breed is the first entry of the type's definition) then `IsoDeadBody.new(animal, false)`. A mannequin: `IsoMannequin.new(cell, square,
getSprite("location_shop_mall_01_68"))` (65 for female), `square:AddSpecialObject(m)`, then `m:setMannequinScriptName(name)`.
