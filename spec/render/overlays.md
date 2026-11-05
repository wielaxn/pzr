# Overlay and attached sprites: what is drawn on top of an object's own sprite

Ledger ids: render.overlays.order.001, render.overlays.tile.001, render.overlays.container.001, render.overlays.missing.001
Tier: exact for the choice of tile overlays (V3 to V6: 1814 of 1814 objects) and of container overlay entries (V8: 34 of 34);
draw order and alpha (V1, V2) source only except where marked; which sprites ours lacks is measured (V10)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

An object is drawn as its own sprite plus up to three layers of extra sprites that sit at the same place: one **overlay
sprite** (books on a shelf, food in a fridge, a television's screen), a list of **attached sprites** (wall details such as skirting and
trim, window details, grime, counter tops, floor blends, the plants of erosion, the pictures of the overlay tables below)
and, on walls, blood splats. Beds, sofas, fridges, sinks, counters, storage furniture, walls and floors get theirs from tables
shipped with the game; the stock chooses among them by a function of the square's coordinates, so the same square shows the
same overlay in every run. The owner's report "some objects miss additions on top of their models" is this: our renderer draws the
attached sprites that the map files attach (`spec/data/map-files.md` O7 to O11) but none of the sprites the tables below give,
and misses some wall overlays. Provenance: `spec/PROVENANCE.md`, entry `spec/render/overlays.md`.

## Inputs

- The object's sprite name and its square (x, y, level z, the room's name; the level z is the second coordinate in the tables' `z=` usage).
- The overlay tables: the Lua files of the install's `media/lua/server/Items/` that call `getTileOverlays():addOverlays(table)` (12
  files, 506 sprites: `TileOverlays`, `TileOverlaysSmooth`, `SeatingOverlays`, `StorageOverlays`, `ApplianceOverlays`,
  `CounterOverlays`, `FixturesOverlays`, `FurnitureOfficeOverlays`, `WallsBrickOverlays`, `FloorTileOverlays`,
  `FloorWoodOverlays`, `FloorStreetOverlays`) and `getContainerOverlays():addOverlays(table)` (`WorldFiller.lua`, 208 sprites).
  They are class A data read at run time by the Lua runtime (never copied into the repository); each table maps a sprite name to a list of entries
  `{name = <room name>, chance = <n>, usage = "<text>", tiles = {<sprite names or "none">}}`.
- For container overlays: the object's container and its item count.

## Outputs

For each object: its overlay sprite (or none) and its list of attached sprites, in draw order.

## Rules

**Drawing**

V1. One object is drawn in this order: its own sprite; its overlay sprite; its attached sprites in list order (the first in the list
    first); wall blood splats; children that are characters. Every one of them is placed by S1 of `spec/render/projection.md` with
    the object's own position, **including the stack offset of `objects.md` P2** (the host's height offset moves its overlays too),
    and gets the object's light colour. A sprite that is not in the texture packs is not drawn and does not stop the others.
    Source: class E read for the order and the shared offset; oracle: 27 kinds of attached wall, window, counter and fixture sprites
    are at the position of their host in the stock (error 0.6 to 4.3 of 255 at the S1 position, `attached.py` of the session, counts
    in V10), which fits the shared position; the order against the overlay sprite is not measured.
V2. Alpha: an attached sprite chosen by the overlay tables (V3) takes the host's alpha as a factor (it fades with the host); the table usage `alpha=<a>`
    draws it white-tinted at alpha a (clamped to 0 to 1). The overlay sprite of a container follows the host's target alpha when the host is
    translucent. Source: class E read; not measured.
V3. **Tile overlays (attached sprites chosen by table).** When an object with a sprite in a tile overlay table is made (a map square is
    loaded) or its overlay is refreshed, one overlay is chosen and, if it is not "none", put at the **front** of its attached list.
    The 506 stock sprites with an entry have only entries named `other` (so the square's room name does not matter in the stock; an entry for
    the room's own name would be tried first, and `other` when none matches). Entries with a usage of `z=0` (12), `tabletop` (28) or none (466); usage `z=n` allows the level n
    only, `z>n` the levels above n, `alpha=a` and `tabletop` as in V2 and V5.
V4. The choice, a pure function of (x, y, z) of the square and of the table:
    1. the candidates are the entries of the object's sprite whose room name matches and whose usage allows the level; none: no overlay;
    2. the generator is seeded with the square's coordinates (seed = z shifted left 16 bits, or y shifted left 32 bits, or x, as 64-bit numbers) and one
       value below the number of candidates is drawn: the entry;
    3. for the `tabletop` usage the object gets no overlay when a later object of the square is a table or a table top (V5);
    4. the generator is seeded again with the absolute values of x, y, z, and a value below the entry's `chance` is drawn; only 0 goes on;
    5. one more value (the next of the same stream, no reseed) below the number of the entry's tiles picks the tile; `none` means no overlay.
    The generator is the public SplitMix64 (increment 0x9E3779B97F4A7C15, multipliers 0xBF58476D1CE4E5B9 and 0x94D049BB133111EB, shifts 30, 27, 31),
    run twice to fill the two 64-bit state words of the public xoroshiro128+ (rotation 55, shifts 14, rotation 36); a draw takes the low 32 bits of
    the sum of the two words, shifts them right one bit, multiplies by the bound and shifts right 31 bits (so a bound of 1 gives 0).
    Source: oracle, `tests/oracle/render/check_tile_overlays.py int-g2` (seven buildings, `objinfo` listings): the prediction names the
    attached sprite the stock lists for **1814 of 1814** objects that have an entry (761 `blends_street_01` floors, 359 interior wood floors, 294 stone floors,
    129 and 68 exterior house walls, 43 wooden walls, 37 counters, 24 storage furniture, 17 bathroom fixtures, 13 and 13 sofas, 9 sinks, 8 stoves, 6
    fridges and others), including the objects that get none. The generator's constants are those of the public algorithms (Blackman and Vigna, "Scrambled
    linear pseudorandom number generators"; Steele, Lea and Flood, "Fast splittable pseudorandom number generators"); their use here is checked by the
    1814 matches (a different seeding or bound gives a large share of mismatches in the same check).
V5. Table tops: a `tabletop` entry's overlay (the pictures of storage furniture, desks, counters seen from above) is removed from an object when something
    stands on it: when a later object of the square is a table or a table top. Source: oracle (all 24 storage furniture and 2 medical objects agree
    only with this rule: without it 13 of 24 and 1 of 2 mismatch); the check runs after the square's objects are all made.
V6. The attached list also holds, before the table overlays are added, the sprites attached by the map rules (`map-files.md` O7 to O11, floor
    blends, wall details, window details, grime) and the erosion plants of `spec/render/erosion.md`; the table overlay is added in front of them.
    Source: class E read (the table overlay is added at the front of the list); the order is not measured.

**Container overlays (the picture of what is on a shelf)**

V7. A container object whose sprite is in a container overlay table, and whose container is not empty, gets an **overlay sprite**: the entry is
    chosen among the entries of the room's name (`other` when none) by one draw below their number from the generator seeded as in V4 step 2; the
    entry has two sprites, a picture for "many" and one for "few"; the "few" picture is used when it exists and the container holds fewer than 7
    items, else the "many" picture. An empty container, or a stove or feeding trough, has none. Source: class E read for V7; oracle for the entry (V8).
V8. Oracle: the 34 shelf and fridge objects of the seven buildings that show an overlay sprite show one of the two sprites of the entry V4 step 2 chooses,
    34 of 34 (shelving `furniture_shelving_01_*` with `books&misc_01_*` and `books&misc_02_*`). Whether an object has items (and how many) depends on the loot
    placement, which is random per world (`spec/data/` loot is not specified here), so the choice between "many" and "few" and whether there is a picture are random.
V9. Televisions: four of the eight televisions of the seven buildings have an overlay sprite whose tile index is the television's own plus 16
    (`appliances_television_01_1` shows `_17`, `_02` shows `_18`, `_07` shows `_23`). **These sprite names are in no texture pack of the install** (the stock tile sheets hold no
    `_17`, `_18`, `_23` of `appliances_television_01`), so nothing is drawn for them: no screen picture appears in the stock frames of the television at (10699, 9385)
    or at (10694, 9354). The rule that decides which televisions carry the name is not known (question R-tv-overlay) and does not matter for drawing. Source: oracle (all packs searched).

**What ours lacks**

V10. Measured on `int-g2` (our frames of the same scenes, `vanilla_offscreen`): of the attached sprites that are visible and unfaded in the stock
     (38 kinds), ours draws all but 11 kinds, 14 instances: `appliances_01_23` (a fridge, `appliances_refrigeration_01_5`), `fixtures_01_17` (a sink), `seating_01_3`, `_9`, `_18` (sofas),
     `storage_01_2` (storage furniture), `walls_interior_detailing_01_12` (1 of 1), `walls_interior_detailing_01_5` (3 of 6), `walls_interior_detailing_01_4` (1 of 3), `f_bushes_1_70` (2 of 2), `f_bushes_1_103`:
     the table overlays of V3 (every `TileOverlay` sprite) and some wall overlays and bush attachments. The shelf picture `books&misc_02_47` (container overlay, V7)
     is the one visible container overlay ours lacks (1 of 1). Ours draws attached sprites placed by the map files
     (window and wall details, counter tops, grime) at their stock positions.

## Ranges and edge cases

- Squares with no room (outside) use the `other` entries. Underground and upper levels use the level z in the seed as a signed number for the entry draw and as an absolute value for the
  chance draw; no stock table has a negative coordinate in the measured scenes (all positive), so the signed-against-absolute difference is source only.
- The overlay is chosen when the square is loaded; a table overlay is not changed by later events (source only; the map-edit removal for table tops of V5 is the one exception).
- An overlay whose picture is missing from the packs is dropped when the client builds the object, so the list the client holds can be shorter than the one a server holds.

## Randomness

V4 and V7 are deterministic functions of the square's coordinates (reproducible, so compared exactly). The loot-dependent parts (V8, which container has items) are random per world.

## Lua-visible API

Names only (class D): `IsoObject:getAttachedAnimSprite()` (each entry: `getName()`, `getParentSprite()`), `getOverlaySprite()`, `setOverlaySprite(name)`,
`getTileOverlays()` and `getContainerOverlays()` with `addOverlays(table)`, `hasOverlays(object)`, `getUnderlyingSpriteNames(overlayName)`.

## Harness

`tests/oracle/render/check_tile_overlays.py RUN` (V3 to V6, exact), `check_stack_offsets.py` (shared offset). Scenes `r_int_*` with the scene key `objinfo` (runs `int-g2`,
`int-g3`). Our renderer's version: the same scene files rendered offscreen, and the list of the attached sprites of our own squares compared with the sidecar's `objects[].at`
by name and order, exactly; the picture comparison counts the attached sprites that are visible in the stock and missing in ours (14 now, target 0).
