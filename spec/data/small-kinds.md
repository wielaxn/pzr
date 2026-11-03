# Small script kinds: mannequins, sound timelines, clocks, physics shapes, animation meshes, engine RPM tables, runtime animations

Ledger id: data.scripts.misc.001 (ragdolls and physics hit reactions: [ragdolls](ragdolls.md))        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the readers of these kinds. Two of them have
a Lua view of their values and were measured: **mannequins** and **sound timelines** (golden `scripts_dump` runs
`20261103T185602Z-e9aa9c` and `20261103T185641Z-7ded7f`, identical; rule checker
`tests/oracle/script_kinds/check_characters.py`: 30 mannequins with list order, 5 sound timelines with 8 key positions,
0 differences; experiment E30 with invented scripts `tests/oracle/script_kinds/scripts/e30_small_kinds.txt`, explore
runs `20261103T185926Z-998879` and `20261103T185948Z-0360a9`: 17 expectations of `check_experiments.py`). The other
kinds have **no Lua view of their values** (their scripts show only their name, bodies and version); for them the
golden confirms that the scripts exist with these names and versions, and every rule about their values is **source
only**, used by rendering, physics and animation that are not specified yet. Provenance entry: `spec/PROVENANCE.md`.

Shared file format: [item-scripts](item-scripts.md) "Grammar" and "Files and order"; generic block rules
([craft-recipes](craft-recipes.md) P1); hash order O1 there; vehicle scripts name engine tables: [vehicles](vehicles.md).

## All kinds

K1. Registration is the same for the kinds below: a block's name is the header text after the kind word with the exact
    kind word removed everywhere (script-kinds S6), trimmed (names may contain spaces: `mannequin Zz Mq Spaced`, E30);
    the full type is `<module>.<name>`. All stock blocks are in module `Base`. Entries are read with the generic block
    rules: the last entry before the closing brace is lost without its comma, the character after a nested block's
    closing brace is skipped (vehicles G2), an entry is cut at its **first** `=` (key and value trimmed). Unless a rule
    says otherwise **keys compare ignoring case**, unknown keys are ignored, and an `Enabled = false` or `DebugOnly = true`
    entry leaves the script out of the lists (E30 `ZzMqDisabled`).
K2. Every one of these scripts has the base getters `getScriptObjectName`, `getScriptObjectFullType`,
    `getScriptObjectType`, `getLoadedScriptBodyCount` (two per definition), `getScriptVersion` (MurmurHash64A over the
    full type and the bodies, item-derived-properties R3), `isEnabled`, `isDebugOnly`, `getObsolete`. Source: golden;
    `check_rules.py` reproduces the version of all 8,156 scripts of the kinds with bodies (evolved recipes, fixings,
    timed actions, models, sounds, vehicles and these nine kinds), 0 differences.
K3. A definition of an existing name is loaded after the earlier script is **reset**, where "reset" is defined per kind
    (below). Source only for kinds other than mannequins and sound timelines (E30); stock repeats none of these names.
K4. Lists. Stock counts: 30 mannequins, 5 sound timelines, 8 clocks, 90 physics shapes, 75 animation meshes, 4 engine RPM
    tables, 2 runtime animations.

## Mannequins (data.scripts.misc.001)

M1. `mannequin <Name> { female, model, texture, animSet, animState, pose, outfit }`. Keys compare ignoring case.
    `female` is a boolean: the value, trimmed, is true when it equals `true` in any case, `1` or `1.0`; anything else
    including a blank value is false (E30: `1` and `1.0` true, `yes` and `FALSE` false, `female = ,` false and the entries
    after it still read). Default true. The six text keys take the trimmed value; a blank value gives none; an entry
    with an empty value is **not** skipped (unlike trait scripts): it overwrites the earlier value with none. A value
    with `=` keeps it (`model = a=b`). Source: E30.
M2. Repeated definition: before the later one is read, `model`, `texture`, `animSet`, `animState`, `pose` and `outfit` are
    cleared; `female` keeps its value. Source: E30 `ZzMqRepeat` (female stayed false, model and pose gone, texture the
    second).
M3. Lua: `getScriptManager():getAllMannequinScripts()` and `getMannequinScript(name)`; getters `getName`, `isFemale`,
    `getModelScriptName`, `getTexture`, `getAnimSet`, `getAnimState`, `getPose`, `getOutfit`. A getter whose value is
    none returns nil. **The list is sorted by name, ignoring case, not in hash order.** Source: golden (all 30
    positions), E30.
M4. Stock: the 30 mannequins use all seven keys (`model` is the key for `getModelScriptName`). The `model` value names a
    model script ([models](models.md)).

## Sound timelines

N1. `soundTimeline <EventName> { <key> = <integer>, ... }`: the block name is the event name (`Object/Fridge/Running`; it
    contains `/`); every entry whose key is non-empty is a named position: the key is kept **as written (case
    sensitive)**, the value is the trimmed text read as an integer and **0 when it is not one** (`abc`, a blank, `1.5`, a
    number above the 32-bit range all give 0; `-5` stays; `  42  ` gives 42). A repeated key keeps the last value. Source:
    E30 `ZzTl/Event/One` (seven keys), `ZzTl/Event/Float`, golden (5 stock: `ElectricityOn` and `idle`).
N2. Repeated definition: the positions are cleared first (E30 `ZzTl/Event/Two`: only the second block's `other`).
N3. Lua: `getAllSoundTimelines()`, `getSoundTimeline(name)`; `getEventName()` (the name); `getPosition(key)` gives the position
    or -1 for a key that was not given. List order: hash order of the names, O1 (N = 5). Source: golden.

## Clocks (source only)

L1. `clock <SpriteName> { replacementSprite, north, handOffset, hand hour { ... }, hand minute { ... } }`; the name is the
    sprite name the clock replaces (stock: `location_community_school_01_32`). Before each read the clock's
    `replacementSprite`, `handOffset`, `north` and the replacement-only flag are cleared. `replacementSprite` is text (blank
    gives none); `north` is a boolean as in M1; `handOffset` is three numbers cut at runs of blanks (any other number of
    pieces leaves 0 0 0); numbers that fail to read are 0. A block with **no nested blocks and neither `handOffset` nor
    `north`** is *replacement only*. Otherwise the `hand` blocks whose id is `hour` or `minute` (any case) are read:
    `length` (default 1), `thickness` (0.1), `texture` (a name; the file is `media/textures/<name>.png`; default
    `white.png`), `textureInfo` (4 numbers: width, height, axis x, axis y; the axis is stored divided by the size; blank
    keys NaN), `rgba` (4 numbers, default 1 1 1 1). A hand block that is read first resets its own values to those
    defaults. Used by the clock objects to draw hands. Source: class E read; stock: 8 clocks, 6 with hands.

## Physics shapes (source only)

H1. `physicsShape <Name> { mesh, translate, rotate, scale, allMeshes, postProcess, undoCoreScale }`: `mesh` is text
    (`physics/ramp10|Segment1`: file and mesh name), `translate` and `rotate` three numbers cut at **single
    spaces** (a missing piece is an error that drops the script; a piece that is not a number reads as 0), `scale` a
    number (default 1; the number rules of item-scripts I4; an unreadable value drops the script), `allMeshes` a boolean (`true` in any case),
    `postProcess` text, `undoCoreScale` a boolean: when true the final `scale` is multiplied by 0.6666667. Not reset
    between definitions. Vehicles name a shape in `physics mesh { physicsShapeScript = Base.<Name> }`. Stock: 90 shapes,
    all with `mesh`, `translate`, `rotate`. Source: class E read; golden only for the names.

## Animation meshes (source only)

A1. `animationsMesh <Name> { meshFile, animationDirectory (repeated), animationPrefix (repeated), keepMeshAnimations,
    postProcess }`: texts as written; `animationDirectory` and `animationPrefix` entries are appended in order;
    `keepMeshAnimations` is a boolean as in M1; a repeated definition clears `meshFile`, both lists and the loaded
    mesh (not `keepMeshAnimations` or `postProcess`). Models name a mesh with their `animationsMesh` key
    ([models](models.md)). Stock: 75 meshes. Source: class E read; golden for the names.

## Vehicle engine RPM tables (source only)

R1. `vehicleEngineRPM <Name> { VERSION = 1, data { gearChange = n, afterGearChange = n } ... }`: the key `VERSION` (upper case)
    must be 0 or 1 or the script fails; up to **8** `data` blocks, in order, each with `gearChange` and
    `afterGearChange` (numbers, an unreadable value is 0; any other key, or a nested block, or a block that is not
    `data`, or a ninth `data` block fails the script); `Name` is the key vehicles use in `engineRPMType`
    ([vehicles](vehicles.md)). Stock: 4 tables (`generic`, `firebird`, `jeep`, `van`), each with 5 `data` blocks. Lua: `getName`.
    Source: class E read; golden for the names.

## Runtime animations (source only)

B1. `animation <Name> { CopyFrame { frame, source, sourceFrame }, CopyFrames { frame, source, sourceFrame1, sourceFrame2 } }`:
    builds an animation clip from frames of existing clips in the order of the blocks; used by the animation system.
    Stock: `Runtime1` (two `CopyFrame`) and `Runtime2` (one `CopyFrames`). Names compare ignoring case. Source: class E
    read (names only); the commands' effect is not specified.

## Ragdolls and physics hit reactions

D1. Specified in [ragdolls](ragdolls.md) (2026-11-03): the 24 ragdoll anchors that are not in the script table are the ones with
    `enabled = false`; their values are still read.

## Harness

`data_scripts` kinds: `mannequin`, `sound_timeline` (props and `extra:positions`), `animation_mesh`, `physics_shape`, `clock`,
`engine_rpm`, `runtime_animation`, `ragdoll`, `physics_hit_reaction` (base getters only: existence, names, bodies and
versions). Checkers: `check_characters.py` (mannequins, timelines), `check_experiments.py --e30m ... --e30t ...`.
