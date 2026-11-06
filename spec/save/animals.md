# Live animal records: hutch occupants, nest-box animals and vehicle animals

Ledger id: save.animal.001          Tier: exact
Pinned build: 42.22 (build 26221929), save version 251. Encodings: [primitives](primitives.md). Related: [corpses](corpses.md) K6 (animal bodies share the gene
record), [chunk-files](chunk-files.md) C9b (hutch object), [vehicles-players](vehicles-players.md) D2 (vehicle block). Provenance: `spec/PROVENANCE.md`, entry
"spec/save/animals.md". Reference codec: `tools/save/animal.py`; checker `tests/oracle/save/check_save.py`; probe `tests/oracle/save/probes/s8_hutch.lua`.

## Behaviour

An animal that is not a roaming one but lives inside a container object is saved as part of that object: the animals inside a chicken hutch, the animal in a
hutch nest box, and the animals on a vehicle (a trailer). Free-roaming animals are saved elsewhere (animal population files `apop_*.bin`, not specified).
Each record is the whole animal: where it is, its needs and statistics, its species, breed and name, its genes, age and size, pregnancy and milk state,
wool and eggs where the species has them, and who it trusts.

## Rules

A1. **Where an animal record sits** (all verified by the probe on a hen hutch with 3 animals inside and 2 in nest boxes; vehicle placement is source only):

    | Place | Wrapper | Record |
    |---|---|---|
    | hutch, inside | the hutch's block: i32 byte length L, then u8 animal count n (any number up to 255) and n records | each record starts with u8 serialise (1) and u8 class id 36 |
    | hutch, nest box | in the nest box record (`chunk-files.md` C9b): u8 egg count, eggs, u8 has animal, then the record | **no** serialise byte and class id |
    | vehicle | the vehicle's last block (D2): i32 byte length L, then u8 has animals and, if 1, i32 count and the records | no serialise byte and class id (source only) |

    A hutch with no animals writes L = 1 and a count of 0 (4 hutches of the earlier golden worlds). The block's length must equal the bytes read
    (a mismatch is corruption). The second half of a two-square hutch (linked position above 0) has no animal block at all.
A2. **Animal record** (after the wrapper's serialise byte and class id where there is one):

    | Field | Type | Notes |
    |---|---|---|
    | zone id | 2 x i64 | the animal zone's 128-bit id; 0 and 0 when it belongs to no zone |
    | x, y, z | 3 x f32 | the animal's own position (a hutch animal keeps the hutch's square: 10915.5, 10041.5) |
    | direction | i32 | 0 to 7 as `corpses.md` K2 |
    | statistics | 24 x f32 | the same 24 character statistics as a player (`vehicles-players.md` D8) |
    | type | str | the animal type: `hen`, `cockerel`, `chick`, ... (30 types, `corpses.md` K6) |
    | breed | str | `rhodeisland` for the chickens of the probe |
    | custom name | str | empty when never named |
    | mod data | Lua table (E7) | always present (count 0 or more) |
    | item id | i32 | |
    | female | b | |
    | animal id | i32 | the animal's own id, unique in the world |
    | gene count, genes | i32 + genes | 13 for the chickens; gene = i32 id, str name, allele, allele (`corpses.md` K6) |
    | attached tree | b | if 1: i32 tree x, i32 tree y |
    | age | i32 | days; 126 in the probe |
    | hours survived | f64 | |
    | save time | i64 | wall clock milliseconds when saved |
    | size | f32 | 0.69 to 0.86 in the probe |
    | attach back to mother | i32 | |
    | has mother | b | if 1: i32 mother's animal id |
    | pregnant | b | if 1: i32 pregnancy time |
    | can have milk | b | |
    | milk quantity, maximum milk | 2 x f32 | |
    | milk removed | i32 | |
    | preferred hutch position | u8 | 1, 2, 3 for the probe's inside animals; 255 (-1) for an animal that was put in a nest box |
    | **wool** | f32 | **only for species `ewe` and `ram`** (the breed has a wool item and the animal's wool gene gives a positive maximum) |
    | fertilized time | i32 | |
    | fertilized | b | |
    | **eggs today** | i32 | **only for species `hen` and `turkeyhen`** (the species lays eggs: 1 per day in the animal definition files) |
    | stress | f32 | |
    | acceptance count, entries | i32 + (i16 player online id, f32 value) | who the animal trusts |
    | weight | f32 | kilograms; 1.0 to 1.9 for the chickens |
    | last pregnancy time, last milk timer | 2 x i64 | |
    | last impregnate time | i32 | |
    | health | f32 | 1.0 for a healthy one |
    | virtual id | f64 | |
    | migration group | str | empty for domestic animals |
    | clutch size | i32 | |
    | on hook | b | if 1: 3 x i32 the hook's square |
    | pet timer | f32 | |
    | wild | b | |
    | online id | i16 | the id packets use; 9606 to 9610 in the probe |

    Source: 5 animals (3 hens/cockerel inside, 2 hens in nest boxes) decode and re-encode byte for byte; the cockerel has no eggs field, the hens have it;
    the field order is the reader's (class E read). The wool rule (`ewe`, `ram`) and the vehicle placement are source only: no sheep or trailer was made. The
    species that lay eggs or carry wool are read from the animal definition files (`media/lua/shared/Definitions/animal/*.lua`: `eggsPerDay` set only for `hen`
    and `turkeyhen`; a `woolType` on the sheep breeds and `maxWool` only for `ewe` and `ram`), so the condition is data, not a constant: an engine should read
    the definitions rather than the two lists above.
A3. **Nest box and eggs.** A nest box record is: u8 egg count, that many sized items (eggs; none in the probe), u8 has animal, then the animal record (A1). The
    hutch ends with f32 hutch dirt, f32 nest dirt and u8 nest box count (4 for a hen hutch); this part is in `chunk-files.md` C9b.

## Ranges and edge cases

- A hutch holds at most 20 animals (hen definition) and the count byte allows 255.
- An animal inside a hutch is not in the animal population files; when the hutch's chunk loads, the animals come back with the hutch.
- Egg items in nest boxes use the ordinary sized item record (`item-records.md` I2); the probe's hens had laid none.
- Roaming animals (`apop_*.bin`), animal tracks of the population and the meta animals are not specified.

## Lua-visible API

`addAnimal`, `IsoHutch.new`, `IsoHutch:addAnimalInside`, `addAnimalInNestBox`, `getAnimalInside`, `IsoAnimal:getData`, `AnimalData:setPreferredHutchPosition`,
`AnimalDefinitions.getDef`: names only.

## Harness

`tests/oracle/save/check_save.py` (5 checks, "live animals in a hutch") over `.local/golden/save/s8/world`; probe `s8_hutch.lua`: builds a hen hutch
(`IsoHutch.new(square, true, HutchDefinitions.hutchs.hutchhen.baseSprite, HutchDefinitions.hutchs.hutchhen, nil)`), adds two hens and a cockerel inside with
preferred positions 1 to 3, and two hens to nest boxes. A synthetic check puts a decoded animal into a decoded vehicle row and round-trips it
(`tools/save/animal.py`, vehicle block), which tests the layout of the wrapper but not the game's output.
