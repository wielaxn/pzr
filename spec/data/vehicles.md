# Vehicle scripts and vehicle templates

Ledger ids: data.vehicles.parse.001, data.vehicletemplates.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `scripts_dump` runs `20261103T185602Z-e9aa9c` and `20261103T185641Z-7ded7f` (identical lines; 241
vehicles, 69 vehicle templates, and the earlier kinds unchanged; the vehicle lines are also identical in the earlier
pair `20261103T183709Z-2c0ec5` and `20261103T183741Z-101241`), the rule checker
`tests/oracle/script_kinds/check_vehicles.py` with its reference reader `vehicle_reader.py` (recomputes every value the
game shows for all 241 vehicles, their 41-part-and-more part lists, and the 69 templates from the install's scripts:
0 differences) and experiment E29 with invented scripts (`tests/oracle/script_kinds/scripts/e29a_vehicles.txt`,
`e29b_vehicle_templates.txt`, `e29c_vehicles_second.txt`; explore runs `20261103T184544Z-e49191` for vehicles and
`20261103T184608Z-fe1708` for templates, repeated after the last additions as `20261103T185106Z-195bcb` and
`20261103T185130Z-bc78d9`: 58 vehicles that load, 24 that must be absent, 8 templates, 0 differences).
Rules that rest on the source alone say "source only"; they concern values the Lua view does not show (listed in
"Not visible to Lua"). Provenance entry: `spec/PROVENANCE.md`. Examples are invented.

Shared file format: [item-scripts](item-scripts.md) "Grammar" and "Files and order"; hash order O1:
[craft-recipes](craft-recipes.md); the kind survey [script-kinds](script-kinds.md). Models named by a vehicle are
[models](models.md) scripts; sounds are [sounds](sounds.md) names; the engine sound table named by `engineRPMType` is
a `vehicleEngineRPM` script (small kinds, not yet specified).

## Behaviour

A `vehicle` block describes one kind of vehicle: its size and physics numbers, wheels, seats, body areas, the
mechanical parts a mechanic can install and remove, the 3D model and its skins, sounds, and its siren. The game builds
a vehicle in the world from the script: parts and their settings are read from it, and the shipped Lua reads part
tables and function names from it (`Vehicles.Create.*`, install and uninstall tables). Most of a vehicle comes from
**templates**: `template vehicle <Name>` blocks that hold ready-made parts, areas, wheels, passengers, physics shapes
and sounds, copied into a vehicle by the key `template` (some pieces) or `template!` (the whole text). The 241 stock
vehicles are built from 69 templates.

## Inputs

All script files (item-scripts "Files and order"). Stock: 241 `vehicle` blocks with 241 distinct names, all in
`generated/vehicles/` (292 files there); 77 `template vehicle` blocks with 69 distinct names, all in module `Base`.
Keys and block shapes with counts are in [script-kinds](script-kinds.md) "Keys and nested blocks per kind".

## Outputs

- Lists `getScriptManager():getAllVehicleScripts()` and `getAllVehicleTemplates()`, lookups `getVehicle(name)` and
  `getVehicleTemplate(name)`.
- A vehicle script's getters (V30), its indexed parts (V31) and the parts of a vehicle made from the script (V32).
- A world that still loads when a vehicle script is wrong: the vehicle is absent (V3).

## Grammar

```
vehicle <Name>
{
    <key> = <value>,                       (top level keys, V8; any order; every entry ends with a comma)
    template = <TemplateName>[/<kind>/<id>],
    template! = <TemplateName>,
    model | area <Id> | attachment <Id> | wheel <Id> | crawlThroughWheel <Id> | passenger <Id> | part <Id>
        | physics <box|sphere|mesh> | skin | lightbar | sound   { ... }
}
template vehicle <Name> { ...same content as a vehicle... }
```

G1. Blocks are read with the generic block rules (craft-recipes P1) and a header's first word is the block kind and its
    second word the block's id (`part Door Front {` has the id `Door`); a header with one word has no id. Block kinds
    and keys compare **case-sensitively** unless a rule says otherwise. Source: E29.
G2. (quirk Q016) **The character right after a closing brace is not looked at** by the block reader (it can be neither `,` nor `{`
    nor `}`). In ordinary files it is a line end and nothing changes. Written `}, key = v,` the comma is lost and the
    next entry reads as `, key = v`, whose key is `, key` and is ignored (E29 `ZzV45AdjacentComma`: `seats = 3` after it
    still worked, `mass = 9` was ignored); `}}` leaves the inner block open so the next entries and blocks join it
    (`ZzV45bAdjacentClose`: the `area` ended up inside the part, the vehicle's `mass` was read as a part key); `}{`
    does not open a block (`ZzV45eAdjacentOpen`). Every kind read with the generic block rules shares this: checked for
    model scripts too (E29 `ZzMdAdjacentComma`: after `attachment ... },` the entry `texture = ZzTexLost` was lost and
    the texture fell back to the mesh name, `shader` after it was kept). Stock files never do this. Source: E29 (V45
    family, model run `20261103T185234Z-83600d`).
G3. (quirk Q015) **Top level entries** (directly in the `vehicle` block or a template): an entry is the text up to a comma. It is cut at
    **every** `=`; the key is the first piece, the value is the second piece, both trimmed (`mass = 5 = 6` gives 5,
    `engineForce = 7=` gives 7, E29 `ZzV08EqualsInValue`). The entry is an **error that removes the whole vehicle**
    when it has no `=` (`mass 5`), when nothing at all follows the `=` (`zombieType =,`), when the second piece is
    empty because `==` follows the key (`mass==5`), when it is empty or only blanks (`mass = 5,,`, `mass = 5,    ,`),
    or when the key's reader fails on the value. An entry whose key is empty is ignored (`= 5, mass = 6,` gave 6).
    A value that is only blanks after the `=` is the empty text (`zombieType = ,`), an error for numbers. Source: E29
    (V06, V07, V07b, V09, V41 family; absent runs).
G4. **Entries inside nested blocks** are cut at the first `=`; the key is the trimmed text before it and the value the
    trimmed text after it. An entry without `=` has the whole text as its key and the empty text as its value and is
    ignored; a key the block does not know is ignored. Such an entry is never an error, except in a `lua` block (V24).
    Source: E29 `ZzV13fNoEqualsInBlock` (entries without `=` in an area and a wheel ignored, the rest read).
G5. A **number** is read as in item-scripts I4 (32-bit float: whitespace around it ignored, sign, fraction, exponent,
    suffix `f F d D`, hexadecimal floating point, `NaN`, `Infinity`), an **integer** as in I3 (signed 32-bit), a
    **boolean** as in I2 (`true` in any case; anything else is false). A number or integer that cannot be read is an
    error that removes the vehicle (E29 `ZzV05BadNumber`, `ZzV11BadInt`). Source: E29 (`ZzV10FloatForms`: `1.5f`, `.5`,
    `1e-2`, `0x1p3`, `7d`, `+3` all read).
G6. A **vector** value is cut at every single space character (not at runs of blanks, not at tabs) and the first 2 or 3
    pieces are read as numbers; extra pieces are ignored (`1 2 3 4` for a 3-vector gives `1 2 3`); too few pieces, or an
    empty piece from two spaces in a row, or a tab inside, is an error that removes the vehicle (E29 `ZzV12ShortVector`,
    `ZzV13DoubleSpaceVector`, `ZzV13cTabVector`, `ZzV13bLongVector`). The `xywh` value of an area (4 numbers) and
    `forcedColor` (3 numbers) follow the same rule (E29 `ZzV13dAreaShort`, `ZzV30bForcedShort`).
G7. `Enabled` and `DebugOnly` (any case) in a vehicle's top level: a non-empty value is compared with `true` ignoring
    case; `enabled = false` leaves the vehicle out of the lists and lookups, `debugOnly = true` too (the oracle is not
    a debug build). The last definition's value wins. Source: E29 (`ZzV31`, `ZzV31b`, `ZzV31c` with `Enabled`; absent).

## Registering vehicles and templates

R1. **Names.** A vehicle's name is the header text after the kind word with every occurrence of the exact text `vehicle`
    removed (script-kinds S6), trimmed; it may contain spaces. The full name is `<module>.<name>` (`Base.CarNormal`);
    `getName`, `getFullName` and `getFullType`. All stock vehicles are in module `Base`.
R2. **Repeated definitions merge.** All definitions of one module and name are applied, in file order, to the same
    script one after the other, **without resetting anything** between them: scalars the later one names are
    replaced, blocks with the same id are merged (V10 to V20), lists are extended. Any error in any definition
    removes the vehicle. Source: E29 `ZzV28Merge` (second file: `seats` 4 to 6, model scale 2 to 3 through the model
    without id, area replaced by id, a new area and part added, part values overwritten).
R3. A vehicle is **loaded in two steps**: every definition is read (R2), then the numbers are finished (V9). An error in
    the second step (a wheel without an id, V9d) also removes the vehicle. The vehicle is then in the lists. A removed,
    disabled (G7) or erroring vehicle is not in `getAllVehicleScripts` and `getVehicle` returns nil; the world loads
    anyway (the server logs `removing script due to load error`). Source: E29.
R4. **Templates are registered when the files are read**, before any vehicle is loaded, so a vehicle may use a template
    defined in a later file. A template header is `template vehicle <Name>`: the header text with every `template`
    removed must be exactly two whitespace-separated words, the first `vehicle`; the second is the name. Other
    headers are not vehicle templates (`template vehicle Zz Two Words` is ignored, `template entity X` is an entity
    template). Several blanks between the words are fine (E29 `ZzTplSpaces`). Source: E29 (templates listed: 7 of 9
    invented; the two others are the ones above).
R5. **A template defined again replaces the earlier one completely** (no merge), whichever file it is in: `ZzTplSelf`
    defined in two blocks of one file and a third block in a second file was left with only the last block's content.
    Stock: 8 of the 77 template blocks repeat a name and the last one counts. Source: E29 (`ZzTplSelf`), stock.
R6. **List orders.** `getAllVehicleScripts`: modules in the order they were first met, and within a module the loaded
    vehicle names in hash order (craft-recipes O1: N is the number of loaded names of that module, buckets from the
    Java string hash, ties in the order the names were first met in the files, base game files first and
    `template_*` files before the others as in item-scripts "Files and order" 2). `getAllVehicleTemplates`: the same
    for the registered template names (N counts each name once). Source: all 241 stock positions and all 69 template
    positions reproduced; E29: positions of the 57 invented vehicles among the 241 + 53 loaded (the count N uses the
    loaded ones only: removed vehicles do not count).
R7. Every vehicle has `getScriptVersion` = MurmurHash64A over the full type and the definition bodies like the other
    kinds (item-derived-properties R3), `getLoadedScriptBodyCount` is twice the number of definitions (source id and
    text). A template has neither bodies nor version (the version reads -1; `getLoadedScriptBodyCount` 0). Source:
    the checker's 8,156 script versions (all kinds with bodies), 0 differences; golden template lines.

## Top level keys (V8)

V8. (quirk Q017) Keys compare case-sensitively except `animalTrailerSize` and `offroadEfficiency` (any case). Unknown keys are ignored.
    The stock scripts use four keys the game does not read, so they have no effect: `brakingForce` (120 uses),
    `frontEndHealth` and `rearEndHealth` (122 each: every stock vehicle's front and rear end health therefore reads
    100; the keys the game reads are `frontEndDurability` and `rearEndDurability`) and `seatNumber` (1). Source: stock
    scripts compared with the golden (`getFrontEndHealth` 100 on all 241), E29 `ZzV04Unknown`, `ZzV03Case`.

| Key | Reader | Default | Notes |
|---|---|---|---|
| `mass` | number | 800 | Lua `getMass` |
| `engineForce` | number | 3000 | `getEngineForce` |
| `engineIdleSpeed` | number | 750 | `getEngineIdleSpeed` |
| `rollInfluence` | number | 0.1 | |
| `steeringIncrement` | number | 0.04 | |
| `steeringClamp` | number | 0.4 | with the fixed largest clamp 0.9 and `maxSpeed` gives V33 |
| `suspensionStiffness`, `suspensionDamping`, `suspensionCompression` | number | 20, 2.3, 4.4 | |
| `suspensionRestLength` | number | 0.6 | scaled (V9) |
| `maxSuspensionTravelCm` | number | 500 | scaled; Lua `getSuspensionTravel` |
| `wheelFriction` | number | 800 | |
| `stoppingMovementForce` | number | 1 | not visible to Lua |
| `animalTrailerSize` | number | 0 | any case |
| `offroadEfficiency` | number | 1 | any case; `getOffroadEfficiency` |
| `maxSpeed` | number | 20 | visible only through V33 |
| `maxSpeedReverse` | number | 40 | source only |
| `playerDamageProtection` | number | 0 | |
| `gearRatioCount` | integer | 4 | |
| `gearRatioR`, `gearRatio1` to `gearRatio8` | number | 7.09 (R); 6.44, 4.1, 2.29, 1.47, 1.0, 0, 0, 0 | source only |
| `frontEndDurability`, `rearEndDurability` | integer | 100, 100 | `getFrontEndHealth`, `getRearEndHealth` |
| `storageCapacity`, `engineLoudness`, `engineQuality` | integer | 100 | |
| `seats` | integer | 2 | |
| `mechanicType` | integer | 0 | adds to item types (V9c) |
| `engineRepairLevel` | integer | 0 | |
| `specialLootChance` | integer | 8 | |
| `specialKeyRingChance` | integer | 0 | `getSpecialKeyRingChance` reads 0 while there is no key ring list (V12) |
| `isSmallVehicle`, `textureMaskEnable` | boolean | true, false | source only |
| `hasSiren` | boolean | false | `getHasSiren` |
| `notKillCrops`, `neverSpawnKey` | boolean | false | `notKillCrops()`, `neverSpawnKey()` |
| `hasLighter` | boolean | true | `hasLighter()` |
| `useChassisPhysicsCollision` | boolean | true | `useChassisPhysicsCollision()` |
| `engineRPMType` | text, trimmed | `jeep` | `getEngineRPMType`; names a `vehicleEngineRPM` script |
| `carMechanicsOverlay`, `carModelName` | text, trimmed | none | `getCarMechanicsOverlay`, `getCarModelName`; an empty value reads as the empty text |
| `textureRust`, `textureMask`, `textureLights`, `textureDamage1Overlay`, `textureDamage1Shell`, `textureDamage2Overlay`, `textureDamage2Shell`, `textureShadow` | text | none | blank gives none; source only (skin textures: V17) |
| `extents`, `centerOfMassOffset`, `physicsChassisShape` | vector 3 | `0.75 0.5 2`, `0 0 0`, `0 0 0` | scaled; `getExtents`, `getCenterOfMassOffset`, `getPhysicsChassisShape` |
| `shadowExtents`, `shadowOffset` | vector 2 | see V9 | scaled |
| `extentsOffset` | vector 2 | `0.5 0.5` | not scaled |
| `forcedColor` | 3 numbers (hue saturation value) separated by single spaces | -1 -1 -1 | `getForcedHue`, `getForcedSat`, `getForcedVal`; -1 means not forced |
| `zombieType` | list cut at `;`, each trimmed | none | `getZombieType`; empty elements are kept (`A; B ;;C` gives `A, B, "", C`); a value of blanks gives one empty element |
| `specialKeyRing` | list cut at `;`, each trimmed, empty elements dropped | none | `getSpecialKeyRing`; each element is then resolved (V12) |
| `template`, `template!` | V19, V20 | | |

Source: stock scripts, E29 (`ZzV25Defaults` and the others), golden getters for every row with a Lua view. Defaults of
rows marked "source only" and the gear ratio defaults have no Lua view.

## Nested blocks

V9. **Finishing** (after all definitions are read; R3). Let `scale` be the `scale` of the first `model` block of the
    vehicle (1 when it has no model; a model without `scale` is 1). All arithmetic is single precision, one operation at
    a time as written.
    a. Multiplied by `scale`: `extents`, `maxSuspensionTravelCm`, `suspensionRestLength`, `centerOfMassOffset`,
       `physicsChassisShape`; `shadowExtents` and `shadowOffset` when the script gave them, otherwise `shadowExtents`
       becomes (extents x, extents z) and `shadowOffset` becomes (centerOfMassOffset x, centerOfMassOffset z), both
       taken after scaling; the `offset` of every `model` block of the vehicle (not those inside parts); the `offset`
       of every attachment; of every physics shape the `offset`, and the `extents` (boxes and meshes) or the `radius`
       (spheres); of every wheel the `radius` and `offset`; of every area `x y w h`; of every passenger position its
       `offset`. Not scaled: `extentsOffset`, rotations, attachment `zoffset`, wheel `width`, part models, the
       numbers of parts and everything else. Source: E29 `ZzV01Scale` and `ZzV02`; the golden of all 241 vehicles (wheel
       radius is checked through V10).
    b. Passenger `switchSeat` ids and a container's `seat` id become the index of the passenger with that id, -1 when
       there is none. Source: E29 `ZzV34Container` (index 1, -1, -1; seat flag true only for a found seat).
    c. For every part with `specificItem` true (the default) that has `itemType` entries, the vehicle's final
       `mechanicType` is written after every entry as decimal digits (`Base.FrontCarDoor` with mechanicType 1 becomes
       `Base.FrontCarDoor1`), whatever the order of `mechanicType` and the part in the file. Parts with `specificItem =
       false` and parts with no `itemType` are unchanged. Source: E29 `ZzV27Mechanic` (`Base.A0;Base.B0`, `Base.C`,
       `Base.D3`, none, `Base.E3` after `mechanicType = 3` with the parts before and after it), golden.
    d. A `wheel` block without an id makes the vehicle fail here (R3). Source: E29 `ZzV42bWheelNoId` (absent).
    e. If the sound block named no alarm sound but named a horn, the horn is used as the alarm sound. Source only.
    f. The crawl offsets are worked out (V10).
V10. **Crawl offsets** (`getCrawlOffsets`, a list of 32-bit numbers; they place the points along the vehicle where a
    character can crawl in). With `scale` already applied: `mz` is the z of the first model's offset (0 without a
    model), `front` = `centerOfMassOffset.z + extents.z / 2`, `rear` = `centerOfMassOffset.z - extents.z / 2`. For
    each wheel whose id contains the text `Left` (case-sensitive), first the `wheel` blocks in order and then the
    `crawlThroughWheel` blocks in order, for i = 0 to 9:
    - z1 = mz + wheel.offset.z + wheel.radius + 0.3 + 0.3 * i is added when z1 + 0.3 <= front and z1 is not
      overlapping;
    - z2 = mz + wheel.offset.z - wheel.radius - 0.3 - 0.3 * i is added when z2 - 0.3 >= rear and z2 is not overlapping.
    A z is *overlapping* when some `wheel` (not a crawl-through wheel) with `Left` in its id has |mz + wheel.offset.z -
    z| < (wheel.radius + 0.3) * 0.99. Then with `poly` = extents.z + 0.3, every value v becomes (extents.z / 2 + 0.15
    + v - centerOfMassOffset.z) / poly, the list is sorted ascending, and for each entry in turn every later entry
    whose distance from it times `poly` is below 0.15 is removed. The constants 0.3, 0.15 and 0.99 are 32-bit
    numbers. A wheel's `radius` defaults to 0.5 here. Source: all 241 stock lists to the last digit (the list is
    read as the shortest text of each number), E29 `ZzV29Crawl`, `ZzV29bCrawlOnlyThrough`, `ZzV42WheelDefault`.

### `model`

M1. `model <id?> { file, offset, rotate, scale, attachmentParent, attachmentSelf, ignoreVehicleScale }`: the id is
    optional. A `model` with an id that an earlier model has (in the same vehicle, or in the same part) is merged into
    it; two models with no id (or blank ids) are the same model. New models are added in order. `scale` is a number
    (default 1), `offset` and `rotate` vectors (default 0 0 0), `attachmentParent` and `attachmentSelf` take the text
    (empty means none), `ignoreVehicleScale` is a boolean (any case of the key; default false; source only).
    Lua: `getModelCount`, `getModelByIndex(i)`: `getId`, `getFile`, `getScale`, `getOffset`, `getRotate`,
    `getAttachmentNameParent`, `getAttachmentNameSelf`; `getModelScale`, `getModelOffset`. Source: E29 `ZzV38Models`
    (the first model's scale 2 then merged to 4, so everything scales by 4; the id-less models merged), golden.

### `area`, `attachment`, `wheel`, `crawlThroughWheel`

A1. `area <id> { xywh = x y w h }`: four numbers separated by single spaces (G6). An area with an existing id is updated.
    Lua: `getAreaCount`, `getArea(i)`: `getId`, `getX`, `getY`, `getW`, `getH`. Source: E29, golden.
A2. `attachment <id> { bone, offset, rotate, canAttach, zoffset, updateconstraint }`: `bone` text (none when not given),
    vectors, `canAttach` a `;` list (not trimmed, none when not given), `zoffset` a number (default 0),
    `updateconstraint` a boolean (the key is lower case; default true). Existing id: updated. Lua: `getAttachmentCount`,
    `getAttachment(i)`, `getId`, `getBone`, `getOffset`, `getRotate`, `getScale` (always 1), `getCanAttach`,
    `getZOffset`, `isUpdateConstraint`. Source: E29 `ZzV01Scale`, golden (ids `trailer`, `trailerfront` in the stock
    templates).
W1. `wheel <id> { model, front, offset, radius, width }`: defaults none, false, `0 0 0`, 0.5, 0.4. A wheel with an
    existing id in the `wheel` list is updated (also by a `crawlThroughWheel` block of that id: the blocks look only
    in the `wheel` list, E29 `ZzV37Wheels`); otherwise it is added to the `wheel` list, or for `crawlThroughWheel` to
    the separate crawl-through list (Lua `getCrawlThroughWheel()` is its count; it is not part of `getWheelCount`).
    Lua: `getWheelCount`, `getWheel(i)`: `getId`, `getOffset`. `front`, `radius`, `width` and `model` have no Lua view;
    `radius` is checked through V10 on 241 vehicles; the others are source only.

### `passenger`

P1. `passenger <id> { area, door, door2, hasRoof, showPassenger, anim <id> {..}, position <id> {..}, switchSeat <id> {..} }`.
    An existing id is updated. `hasRoof` defaults to true, `showPassenger` false, the texts to none. Lua:
    `getPassengerCount`, `getPassenger(i)`, `getId`, `getPositionCount`, `getPosition(i)`, `getPositionById`.
P2. `position <id> { rotate, offset, area }`: vectors default `0 0 0`, `area` text (empty means none). A `position` or
    `switchSeat` block with **no entries at all** removes the entry of that id, if there is one, and creates nothing
    (E29 `ZzV21Remove`: `position inside { }` removed the position; the passenger kept `outside`). A second block of an
    existing id updates it (E29: `inside` offset then rotate). Lua `Position`: `getId`, `getOffset`, `getRotate`,
    `getArea`.
P3. `switchSeat <id> { anim, rate, sound }`: rate default 1; `sound` empty means none. `anim <id> { ... }` in a passenger
    uses the part anim keys (T-A below). No Lua view: source only (E29 `ZzV21Remove` removed a switch seat; not
    visible).
P4. **Copying a passenger from a template (V19) does not copy the positions' `area`** (the copy has id, offset and rotation
    only). Stock vehicles that take passengers from templates have positions without areas, so nothing changes there.
    Source: E29 `ZzV14TemplateFull` and `ZzV16Partial` (area `ZzAreaA` of the template's `outside` position is nil on the
    vehicle); positions copied other ways are not affected. Everything else of a passenger is copied.

### `part`

T1. `part <id> { area, mechanicArea, itemType, parent, mechanicRequireKey, repairMechanic, setAllModelsVisible, wheel,
    category, durability, specificItem, hasLightsRear, ...blocks }`. A part with an existing id is updated: only the
    keys and blocks the new block names change. Defaults: texts none, `setAllModelsVisible` true, `specificItem`
    true, the other booleans false, `durability` 0. `area` and `parent` take empty to mean none; `mechanicArea`,
    `wheel` and `category` keep any text. `itemType` is a `;` list (not trimmed) replacing the old list as a whole.
    `hasLightsRear` has no Lua view (source only). A part without an id is kept as a part with no id (E29
    `ZzV43PartNoId`). Source: E29 `ZzV19PartMerge`, `ZzV33Parents`, golden.
T2. Glob: when the id of a `part` block (or `passenger` block, T10) contains `*`, the block is applied **to each part
    that exists at that point** whose id matches the pattern, once per match, and creates nothing; no match does
    nothing. The pattern is matched against the whole id with `*` standing for any run of characters; other characters
    are pattern characters of a regular expression (source only). Stock: `part Door*`, `part EngineDoor*`,
    `part TrunkDoor*` in the sound templates. Source: E29 `ZzV20Glob` (`*Part*`, `ZzPart*`, `Nothing*`, `*` all
    handled), golden anims of 241 vehicles.
T3. Blocks of a part:
    - `anim <id> { angle, anim, animate, loop, reverse, rate, offset, sound }` merged by id (E29 `ZzV19PartMerge`: `Open`
      changed, `Close` added); `rate` default 1, `animate` default true, the booleans false, `angle` and `offset`
      `0 0 0`. Lua sees only whether an anim with an id exists (`getAnimById`); the values are source only.
    - `container { capacity, conditionAffectsCapacity, contentType, seat, soundMap, test }`: a part's container is
      created by the first such block and merged by later ones (E29: `capacity` 30 became 50). `capacity` integer
      (default 0), `contentType` text, `seat` a passenger id (V9b), `soundMap` = `<name> <file>` exactly two
      blank-separated words with a non-empty first word (E29 `ZzV34Container`: a one-word value and a three-word value
      were ignored; the name is case-sensitive: `containerput` stored nothing), stored by name; the vehicle part
      answers the container sounds for the names `ContainerOpen`, `ContainerClose`, `ContainerPut`, `ContainerTake`
      (E29, golden); `conditionAffectsCapacity` (boolean) and `test` (a Lua function name) have no Lua view (source
      only).
    - `door { }` (no keys are read; the part is a door), `window { openable }` (boolean, default false; a second block
      replaces the first), `lua { name = Function, ... }`, `model <id?> { ... }` (M1, in the part's own list; Lua
      `getModelCount`, `getModel(i)`), `table <id> { ... }`.
    - `lua`: a map of name to text. **An entry without `=` is an error that removes the vehicle** (E29
      `ZzV36LuaNoEquals`). An empty value is stored as the empty text (`create = ` gives ``). A second `lua` block
      **replaces** the whole map (E29 `ZzV36cLuaTwice`: only `update`). The map is what `getLuaFunction(name)` reads
      on a vehicle part.
    - `table <id> { key = value, ..., <name> { ... } }`: a Lua table kept under the id; `getTable(id)` gives a copy. A
      second block with the same id **merges** into the existing table. Keys that are only digits become numbers
      (`007` is the number 7), any other key stays text (`1x`); values are the trimmed texts, an **empty value removes
      the key**; a nested block is a nested table under the key (its type word is the key), merged into an existing
      table of that key. Source: E29 `ZzV35Tables` (`a`: numeric keys 1, 2, 7, `x` removed by a second block, `nested`
      merged from two blocks, `deeper` kept), golden tables of 2,141 stock blocks.
T4. Lua view of a part of a vehicle made from the script (V32): `getId`, `getArea`, `getCategory`, `getMechanicArea`,
    `getItemType` (the list after V9c, nil without `itemType`), `isSpecificItem`, `getParent` (the part whose id the
    `parent` names, nil when none matches), `getChildCount`, `isSetAllModelsVisible`, `getWheelIndex` (index of the
    wheel with the id in `wheel`, -1), `getDurability`, `isContainer`, `getContainerCapacity`, `getContainerContentType`,
    `getContainerSeatNumber`, `getContainerOpenSound`, `getContainerCloseSound`, `getContainerPutSound`,
    `getContainerTakeSound`, `isSeat` (the container named a seat that exists), `isVehicleTrunk` (the id contains
    `truckbed`, any case), `getDoor`, `getWindow` (`isOpenable`), `getLuaFunction(name)`, `getTable(name)`,
    `getAnimById(id)`, `getScriptPart()` (script part: `getId`, `getMechanicArea`, `getDurability`,
    `isMechanicRequireKey`, `isRepairMechanic`, `getModelCount`, `getModel(i)`, `getModelById(id)`).

### `physics`, `skin`, `lightbar`, `sound`

Y1. `physics <box|sphere|mesh> { extents, offset, radius, rotate, physicsShapeScript, scale }`: keys compare in any case; the
    id must be exactly `box`, `sphere` or `mesh` (lower case; `BOX` and `cylinder` give no shape). `scale = s` sets
    all three extents to `s`. A box with any extent <= 0, a sphere with a radius <= 0, and a mesh with no
    `physicsShapeScript` are dropped; a mesh with extents x <= 0 gets extents 1 1 1. A vehicle keeps at most **10**
    shapes: blocks that are dropped do not count, and valid ones after the tenth are ignored. Lua: `getPhysicsShapeCount`,
    `getPhysicsShape(i)`: `getTypeString`, `getOffset`, `getExtents`, `getRotate`, `getRadius`,
    `getPhysicsShapeScript`. Source: E29 `ZzV22Physics` (10 kept; case rules; scale), `ZzV01Scale`, golden.
Y2. Copying shapes from a template replaces the vehicle's whole shape list with the template's and sets
    `useChassisPhysicsCollision` from the template (E29 `ZzV22bChassisOff`; stock templates `*Collision`).
K1. `skin { texture, textureRust, ... }`: a skin whose `texture` is missing or blank is dropped; the others are listed in
    order. Lua: `getSkinCount`, and through a vehicle made from the script `getSkin()` after `setSkinIndex(i)` gives the
    skin texture (`setSkinIndex` accepts 0 to the count). The other textures of a skin are source only. Source: E29
    `ZzV23Skins` (3 skin blocks without usable texture dropped; two kept, `ZzSkin1`, `ZzSkin2`).
L1. `lightbar { soundSiren, soundSiren0, soundSiren1, soundSiren2, leftCol, rightCol }`: if the block has **at least one
    entry**, the vehicle's siren is enabled and a part with the id `lightbar` is appended unless a part of that id
    exists (E29 `ZzV24Lightbar`: part added; `ZzV24bLightbarEmpty`: empty block adds nothing; `ZzV24cLightbarExisting`:
    existing part kept with its own category). `leftCol` and `rightCol` are three numbers separated by `;` (fewer than
    three is an error that removes the vehicle, `ZzV24dLightbarBadColor`). `soundSiren = X` sets the three siren sounds
    `XYelp`, `XWall`, `XAlarm`. Colours and sirens are source only; `hasSiren` (V8) is a separate key and does not
    create the part.
S1. `sound { alarm, alarmLoop, backSignal, engine, engineStart, engineTurnOff, handBrake, horn, ignitionFail,
    ignitionFailNoPower }`: each key sets one sound name (blank gives none); `alarm` and `alarmLoop` are
    blank-separated lists that are appended to; the names of the keys the block mentions are remembered. Source only
    (no Lua view): E29 does not check it. `template` copies **only** `backSignal`, `engine`, `engineStart`,
    `engineTurnOff`, `handBrake`, `ignitionFail` and `ignitionFailNoPower` of the keys the template block mentioned
    (not `horn` or the alarm lists).

## Templates (data.vehicletemplates.parse.001)

V19. `template = <Name>` copies from the named template into the vehicle at that point of the file:
    - `template = Name`: all areas, parts, passengers, sound names (S1), wheels and physics shapes (Y2) of the
      template's script, in the template's order. Not copied: top-level numbers, models, attachments, skins, lightbar,
      crawl-through wheels.
    - `template = Name/area/<id>`, `/part/<id>`, `/passenger/<id>`, `/wheel/<id>`: only that element; `/physics/<anything>`
      copies the whole shape list as above (the third word must be present). The pieces are trimmed (`ZzTplA / area /
      ZzAreaB` works).
    - An element whose id the vehicle already has **replaces it at the same position**, otherwise it is appended (E29
      `ZzV18Replace`, `ZzV18bReplaceOrder`).
    - Copies are independent copies (parts keep their tables, functions, anims, models, container, door, window).
    Errors are logged and ignored, the vehicle still loads (E29 `ZzV17Errors`): an unknown template; a name with a `/`
    and fewer than 2 or more than 3 pieces, or an empty piece; an unknown kind word (`bogus`); a missing third piece for
    area, part, passenger, wheel and physics; an element that does not exist in the template.
V20. `template! = <Name>` runs the template's whole text as if it stood in the vehicle at that place: its keys set
    values (a later key in the vehicle overrides, an earlier one is overridden: E29 `ZzV15bBangOrder`: the template's
    `mass = 111` replaced the vehicle's earlier `mass = 5` and the vehicle's later `seats = 3` stayed), its blocks are
    merged, its own `template` lines run. An unknown template is logged and ignored (E29 `ZzV17Errors`). An error
    inside the text (a bad number in the template) removes the vehicle (E29 `ZzV39eBadBang`, `ZzV39bTemplateSelf`).
V21. A template's own script is read once, the first time a vehicle needs it, with the same rules as a vehicle without
    the finishing step (no scale, no mod type suffix, no crawl offsets, no name: `getFullName` reads `Base.null`).
    **A reading error inside the template when a vehicle copies it with `template =` is logged and the part of the
    template read before the error is used**: the vehicle still loads (E29 `ZzV39dBadCopy`: `ZzTplBad2` has an area, a
    bad `mass`, another area; the vehicle got the first area only; with `template!` the vehicle is removed,
    `ZzV39eBadBang`). Templates may use `template =` themselves (E29 `ZzTplNest` copied
    `ZzTplB` into itself, then `ZzV39Template` copied both).
V22. Lua view of a template: `getAllVehicleTemplates()` elements have the base script getters (`getScriptObjectName`,
    `getScriptObjectFullType` (`Base.<name>`), `getScriptObjectType` (`VehicleTemplate`), `isEnabled`,
    `isDebugOnly`, `getObsolete`, `getScriptVersion` -1); `getScript()` gives the unfinished vehicle script of V21 with
    the getters of V30. Source: golden (69 lines: every area, wheel, attachment, part and passenger as in V9 without
    scale), E29 (7 lines).

## Lua view (data.vehicles.parse.001)

V30. Script getters read in the dump (all with zero arguments): `getName`, `getFullName`, `getFullType`, `getFileName`
    (the relative path of the file that held the last definition, e.g. `media/scripts/generated/vehicles/vehicle_car_normal.txt`),
    `getModelScale`, `getModelCount`, `getAreaCount`, `getAttachmentCount`, `getWheelCount`, `getCrawlThroughWheel`,
    `getPassengerCount`, `getPhysicsShapeCount`, `getSkinCount`, `getPartCount`, `getMass`, `getEngineForce`,
    `getEngineIdleSpeed`, `getEngineLoudness`, `getEngineQuality`, `getEngineRPMType`, `getEngineRepairLevel`,
    `getForcedHue/Sat/Val`, `getFrontEndHealth`, `getRearEndHealth`, `getStorageCapacity`, `getGearRatioCount`,
    `getHasSiren`, `getHeadlightConfigLevel` (always 2), `getMechanicType`, `getOffroadEfficiency`,
    `getPlayerDamageProtection`, `getRollInfluence`, `getSeats`, `getSpecialKeyRingChance`, `getSpecialLootChance`,
    `getSteeringIncrement`, `getSuspensionCompression/Damping/RestLength/Stiffness/Travel`, `getWheelFriction`,
    `getAnimalTrailerSize`, `getCarModelName`, `getCarMechanicsOverlay`, `hasLighter`, `hasPhysicsChassisShape` (the
    chassis vector's squared length is above 0), `hasSpecialKeyRing`, `notKillCrops`, `neverSpawnKey`,
    `useChassisPhysicsCollision`, `getZombieType`, `getSpecialKeyRing`, `getCrawlOffsets`, and the base getters
    (`getScriptObjectName` and the rest, R7). A getter whose value is nil is left out of the dump.
V31. (quirk Q019) Indexed getters (index from 0): `getModelByIndex`, `getAttachment`, `getArea`, `getWheel`, `getPassenger`,
    `getPhysicsShape`, `getPart`; by id: `getAreaById`, `getPartById`, `getWheelById`, `getPassengerById`,
    `getAttachmentById`, `getModelById`, `getIndexOfAreaById/PartById/WheelById`, `getPassengerIndex`. Called without
    their argument these raise an error that the Lua `pcall` cannot catch, so a generic reader must not call them (the
    dump reads them through the counts).
V32. A vehicle made from the script (not placed in the world) exposes the parts of V30: `BaseVehicle.new(cell)`,
    `setScriptName(fullName)`, `setScript()`, `getPartCount()`, `getPartByIndex(i)`, `getSkin()`, `setSkinIndex(i)`.
V33. `getSteeringClamp(speed)`: with d = 1 - min(|speed| / maxSpeed, 1): (0.9 - steeringClamp) * d + steeringClamp, in 32-bit
    numbers (the 0.9 is fixed). Source: all 241 stock vehicles at six speeds (this is where `maxSpeed` is checked), E29.

## Item names in lists (V12)

V12. After finishing, each element of `specialKeyRing` that has no `.` is looked up as an item name: in the module of the
    vehicle (`Base`) first, then in the other modules in order; the full name of the found item replaces it; when no item
    has that name the element becomes `???.<name>`. Elements with a `.` are kept as written, existing or not. Source:
    E29 `ZzV26Lists` (`KeyRing_Hotdog` became `Base.KeyRing_Hotdog`, `NoSuchItem` became `???.NoSuchItem`,
    `Base.Nonexistent` kept), golden.

## Not visible to Lua (source only)

Wheel `front`, `width`, `model` (radius is checked); gear ratios, `maxSpeedReverse`, `isSmallVehicle`,
`textureMaskEnable`, `stoppingMovementForce`; the nine texture keys of the vehicle and of skins other than the first
texture; anim values, `door`, `hasLightsRear`, container `test` and `conditionAffectsCapacity`; passenger anims,
switch seats, doors, `hasRoof`, `showPassenger`; the sound block (S1) and the lightbar colours and siren sounds (L1);
model `ignoreVehicleScale`; the alarm fallback (V9e). These follow the source's reading described above and the stock
scripts use them; no oracle run could read them. They are used by rendering, physics and sound, which are not
specified here.

## Ranges and edge cases

- A vehicle with no `model` has scale 1 (E29 `ZzV02NoModel`), no wheels is a burnt wreck (a vehicle with 0 wheels is
  picked for burnt vehicles), no passengers is fine.
- Block ids may repeat in templates: later wins by replacement (V19).
- A block header with no id: `model`, `skin`, `lightbar`, `sound` need none; for the others an id-less block creates an
  element without id (a part, E29 `ZzV43PartNoId`) or fails finishing (a wheel, V9d).
- Names are case-sensitive; vehicle names that differ in case are two vehicles.
- Mods: files in a mod's scripts folders are read after the base game's (item-scripts "Files and order"); a mod may
  define a template used by base vehicles and may extend a base vehicle by repeating its name (R2).

## Randomness

None in the scripts. `getRandomZombieType` and `getRandomSpecialKeyRing` pick uniformly from their lists (source only).

## Harness

`data_scripts` (`tools/parity/data_scripts/`) compares the `vehicle` and `vehicle_template` lines of the golden
`scripts_dump` with the engine's: every property, the `extra` fields listed in its README, the part lists with tables,
functions, anims, containers and models. Rule checker `tests/oracle/script_kinds/check_vehicles.py` (stock) and
`check_vehicles.py --mod ... --vehicle-run ... --template-run ...` (E29).
