# WorldDictionary.bin: the save's registry of item types, entities and names

Ledger ids: save.dictionary.001          Tier: exact
Pinned build: 42.22 (build 26221929). Encodings: [primitives](primitives.md). Provenance: `spec/PROVENANCE.md`, entry
"spec/save/world-dictionary.md". Reference codec: `tools/save/worlddict.py`; checker `tests/oracle/save/check_save.py`.

## Behaviour

Every world carries its own table that turns the small numbers stored in its files into names: the i16 item registry ids
of item records (and of a few object fields), the i16 entity registry ids, the i8 object-name ids and the i32 sprite-name ids
of objects. The table is built when the world is created from the scripts that are loaded (game plus mods) and extended when
new scripts appear; ids are not reused, so an old save keeps its numbers when mods are added or removed (source only). The file is rewritten
when the server saves (observed: one copy per run); two readable copies of it are written beside it (`WorldDictionaryReadable.lua`, the current table as Lua
text, and `WorldDictionaryLog.lua`, an append-only log of every registration, about 1 MB; neither is needed to read a save).

## Rules

W1. File layout (version 1 of the dictionary, i32 at offset 0; the whole file is one record):

    | Field | Type |
    |---|---|
    | dictionary version | i32 (1) |
    | next item/entity registry id | i16 (5311 in the golden worlds) |
    | next object-name id | i8 (46) |
    | next sprite-name id | i32 (0) |
    | mod count m, then m strings | i32, strings: mod ids that registered scripts (`pz-vanilla` is entry 0) |
    | module count q, then q strings | i32, strings: script module names (`Base`) |
    | item count, then item entries | i32, W2 |
    | entity count, then entity entries | i32, W2 (entity = a buildable or other script entity) |
    | object-name count, then (i8 id, string) | i32 (46 names in the golden worlds: the tree species names) |
    | sprite-name count, then (i32 id, string) | i32 (0 in the golden worlds: sprite names are written into objects as strings until registered) |
    | string register count, then registers | i32, W3 (1 in the golden worlds: `Generic`, empty) |
    | script register count, then registers | i32, W3 (3: `SpriteConfigs` 210 entries, `SpriteOverlayConfigs` 8, `ContextMenuConfigs` 0) |

    Source: 69 of 69 `WorldDictionary.bin` files of the scratch worlds (115,385 to 132,877 bytes) decode and re-encode identically.
W2. **Item or entity entry**: i16 registry id; module index (i8 when q is 127 or less, otherwise i16) into the module list; string type name (without the
    module: `Bag_ClothSatchel_Denim`); u8 flags (bit 1 modded: a mod index follows, i8 or i16 by the same rule against m; bit 2 exists in vanilla; bit 4 obsolete;
    bit 8 removed; bit 16 overridden by mods: one mod index follows or, with bit 32, a u8 count and that many mod indexes). The full type is `module.name`. Item
    ids run 0 to 5,091 (5,092 items) and entity ids start at 5,120 (219 entities) in the golden worlds, all unmodded (flags 2 on every entry).
W3. **Register** (strings and scripts): string register name; i32 block length B; then, inside the block, i16 next id, i32 entry count, entries; the block ends exactly B
    bytes after its length field. Entry: u8 flags (bit 1: the text starts with `Base.`, which was removed; the flags byte is 3 on all 210 SpriteConfigs entries, so bit 2 is also used; its meaning is
    not determined), i16 id, then for script registers an i64 version, then the string text. Source: the 3 script registers and the string register of the golden worlds.
W4. **Registry ids are stable for one install.** 63 of the 69 dictionaries created in separate runs with different seeds are byte-identical (the other six differ by a
    handful of extra entries from a mod or a script set); the ids of the item types in the packets of the capture runs equal the ids of a golden world's dictionary
    (635 of 635 type 125 packets decode with a golden world's registry). So for the stock scripts of the pinned build the id of an item type is a fixed number;
    an engine that creates a world must still **assign** ids exactly as the stock does only if it wants the worlds to be interchangeable with the original's
    (open: the assignment order is not determined, QUESTIONS save.dictionary.order.001; the entries are written in ascending id order, but the names in that order are not alphabetical (the assignment order was not compared with the script files)).
W5. Reading: an id missing from the table is an error for the stock game (the object or item is skipped); our reader treats it as V3 (keep bytes).

## Lua-visible API

None for the table itself (item ids appear in Lua only as full type names).

## Harness

`tests/oracle/save/check_save.py`: 3 golden worlds; `tools/save/roundtrip_world.py` over all 69 scratch worlds: 69 of 69 identical.
