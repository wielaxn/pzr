# Save formats: encodings shared by every file, and versions

Ledger ids: save.encoding.001, save.version.001          Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`). World (save) version written by this build: **251**.
Provenance: `spec/PROVENANCE.md`, entry "spec/save/primitives.md". Checker: `tests/oracle/save/check_save.py`; reference
codecs (our own code, Python): `tools/save/`.

Every layout in `spec/save/` is built from the pieces below. The other files of this directory say which pieces appear
where. A "record" is a run of bytes with no padding or alignment between fields.

## Rules

E1. **Byte order is big-endian** for every integer and float in every save file and database blob (i16, i32, i64, f32, f64).
    A `u8` flag byte has no order. Source: all 1,344 chunk files, 3 world dictionaries, 44 vehicle rows and 3 player rows of
    the golden worlds re-encode byte for byte with big-endian codecs.
E2. **Nothing is compressed on disk.** Chunk files, vehicle and player blobs, the dictionary and the small files are raw
    bytes. (The network sends chunks as one zlib stream, see `spec/protocol/packets-first-set.md`; that is a transport
    layer, the inflated body is the chunk file layout of `chunk-files.md` without the 17-byte head.) The only zip in a
    world folder is `map_visited_server/<user>.zip` (a per-player visited-squares bitmap, not specified).
E3. **Strings**: an i16 byte length (never negative; 0 is the empty string, and the writer stores an absent string as the
    empty string), then that many UTF-8 bytes. No terminator. Strings longer than 32,767 bytes cannot be stored. The parsers
    keep strings as bytes so that bad UTF-8 round-trips.
E4. **Booleans** are one byte, 0 or 1; any non-zero byte reads as true. Keep the raw byte when rewriting. The stock writer never writes
    another value (`corpses.md` B1: 40,438 boolean fields in the golden chunk files are 0 or 1, and every boolean write in the squares, objects, items,
    containers, visuals, vehicles, bodies and erosion routines is a literal 1 or 0), so a reader may refuse a boolean byte above 1 as a damaged
    file; only a hand-edited or foreign file could hold one.
E5. **Floats** are IEEE 754 binary32/64. Where a float is stored as one byte (colours, erosion noise, tints) the byte is
    `round(value * 255)` clamped to 0..255; the exact packing is not needed to copy a record, only to edit it.
E6. **Flag-byte headers ("optional field blocks").** Many records start with a flag integer whose set bits say which
    optional fields follow, in ascending bit order. The flag integer is 1, 2, 4 or 8 bytes wide depending on the record
    (the width is given where the record is defined). The flag integer sits **before** the fields it describes in the
    file. A record whose second-level flag integer would be 0 omits it entirely and clears the "second-level present" bit
    (bit 64 for object, square and item headers). Bits that carry no data (pure booleans) are listed in the record's table
    with "no data". Flag bits that no field in this spec uses are never set by the stock writer in the golden files
    (checked on the golden worlds: 95,344 square headers, 153,417 object headers, 6,550 object second-level words and 6,098 item headers and second-level words, no unlisted bit); a reader should fail on an
    unlisted bit rather than guess. A block can be present but empty (an object's attached-sprite list with count 0, a food's spice list with count
    0, a clothing patch table with count 0, a wall blood list with count 0): keep "absent" and "present, count 0" apart (`corpses.md` Z1 to Z4 lists which
    blocks the writer can leave empty and which it never does). The writer never sets two region-count bits in a natural-ground record, a stage byte
    below 5, or a region count byte below 5 (`corpses.md` Z5).
E7. **Lua table ("mod data") record**: i32 entry count, then per entry a key and a value, each a type byte and a payload:
    type 0 string (E3), type 1 f64, type 2 nested table (this record), type 3 boolean (1 byte). Keys are type 0 or 1 only.
    Entry order is the order the game's hash table iterated in and is **not** canonical: keep the order as read. Values of
    other types (functions, userdata, items) are dropped by the writer. Source: 4 object tables, 40 item tables, 2 square
    tables and 15 global-object-system files in the golden worlds, all round-trip. The depth is not limited by the format.
E8. **Entity block** (component data attached to an object, an item, a world item or a vehicle part): u8 component count; per
    component an i32 length L, a u16 component type id, and L - 2 bytes of component payload. The framing is specified and
    verified (all blocks in the golden worlds round-trip); the payloads are kept as bytes (see `chunk-files.md`, "open").
E9. **Sprite references** inside objects are i32 sprite ids: for tile sheets the id is `(sheet number - 1) * 1024 + tile
    index` (`spec/data/tile-definitions.md` F5), -1 is "no sprite". Names (object names, sprite names) can instead be
    stored as ids of the world's own dictionary (`world-dictionary.md`).
E10. **Item registry ids** are i16 values from the same world dictionary (`world-dictionary.md`), not from the scripts.
E11. **Atomic writes.** The stock writer writes the dictionary and the global mod data to a `.tmp`-style sibling and copies it
    over the final name; chunk files are truncated and rewritten in place. A reader must tolerate both (source: class E
    read; the leftover `.tmp` files are not present in any golden world).
E12. **CRC.** The chunk file carries a CRC-32 (the standard zlib/IEEE polynomial) over bytes 17 to the end, stored in the 8 bytes
    at offset 9 as an i64 whose upper 32 bits are zero. The reader of the stock game checks length and CRC and refuses a
    file that fails. Verified on 1,344 of 1,344 files (`chunk-files.md` C1).

## Versions

V1. The pinned build writes version **251** in every file that has a version field and refuses (reads nothing from) a file
    whose version is greater than 251. Where the version sits:
    chunk files: i32 at offset 1; magic files (`GMTM`, `GLOS`, `WGEN`, `WMSY`, `META`, `ZONE`, `BSMT`, `SAND`): i32 at offset 4;
    plain files (`id_manager_data.bin`, `important_area_data.bin`, `reanimated.bin`, `global_mod_data.bin`, `iTrack.bin`,
    `map_ver.bin`, 34 bytes: version then more fields, not specified): i32 at offset 0; `players.db` and `vehicles.db`: the `worldversion` column; item and object records carry
    no version of their own and use the version of the file they sit in. The world dictionary has its own version, 1
    (offset 0). Source: header survey of all 69 scratch worlds (every version field reads 251 except the dictionary's own 1).
V2. **A save from an older build is read with the version-conditional rules below, then written in 251 on the next save.**
    There is no separate converter step for versions 196 to 250 (source only; the chunk, item, object, vehicle and
    dictionary readers branch on the version). Saves older than the oldest rule in the table, and the legacy single-file map
    conversion, are not specified. Rules the readers branch on (all source only; no older save exists locally):

    | Version | Where | Difference below this version |
    |---|---|---|
    | 196 | vehicle | the "previously moved" byte is absent |
    | 199 | corpse | an i16 instead of the 8-byte object id |
    | 200 | vehicle part | no trailing entity block flag |
    | 204 | hutch | no sprite name, no egg-door byte |
    | 206 | chunk | the square flag word is one byte (shifted left 32 by the reader), the level range is fixed 0..7, spawned rooms are an i8 count of i32; light switch room id is an i32 |
    | 209, 210, 214, 221 | chunk | the blending-done byte, the blending flags and partial byte, the attachment state, the attachment coordinate list appear at 209, 210, 214, 221 |
    | 212 | vehicle, hutch | the animals block has no length prefix |
    | 213 | compost bin | no health fields |
    | 219 | trap | no explosion duration and start time |
    | 220 | item | the use count is an i16 (flag bit 1) and flag bit 2 holds an extra byte |
    | 222, 225, 226 | corpse, literature | rot stage at death (222), rotten texture and skeleton icon (225), literature flag short (was a byte) and learned recipes (226) |
    | 229 | vehicle | an extra string precedes the mechanical id; no alarm start time and sound |
    | 232 | item | the world rotation is two i32 (y then x) and a legacy bit 8388608 holds an i32 |
    | 242, 246 | fire, corpse | fire has no saved wall-clock time (242); corpse has no animal genetics (246) |
    | 248 | build object | the "need:" entries of its mod data are moved into its build-materials table on load |
    | 250, 251 | vehicle | "towed by" id (250), "attempted key drop" byte (251) |

    Our writer writes only 251; our reader may refuse everything older until a compatibility step is scheduled.
V3. **Unknown or newer data is never silently dropped by our reader**: an unlisted flag bit, an unknown object class id or an
    unknown item kind is an error that names the file and offset (tools/save does this); the engine's rule is to keep the
    unparsed record as bytes (`architecture.md`, "Saves must round-trip").

## Quirks and notes

- Item groups inside a container are written grouped by item type in the order of first appearance, not in the container's
  own item order (`item-records.md` I6). Rewriting a container from our list order is therefore not byte-identical to
  what the stock game would write for the same contents; round-trip means "keep the groups as read".
- The mod-data entry order (E7) and the order of the dictionary's entries (`world-dictionary.md`) are hash-table orders.

## Harness

`tests/oracle/save/check_save.py` (round trip, meaning checks, packet bodies). Ledger rows: `spec/ledger/save.tsv`.
