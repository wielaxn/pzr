# Model scripts: meshes, textures and attachments

Ledger id: data.models.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `scripts_dump` runs `20261103T181359Z-365855` and `20261103T181426Z-bdcb8a` (identical lines;
3845 models), the rule checker `tests/oracle/script_kinds/check_rules.py` (recomputes every model value, the list order
and the attachments from the install's scripts: 0 differences) and experiment E27 with invented scripts
(`tests/oracle/script_kinds/`). Rules that rest on the source alone say "source only". Provenance entry:
`spec/PROVENANCE.md`. Examples are invented.

Shared file format: [item-scripts](item-scripts.md); generic block rules and hash order O1:
[craft-recipes](craft-recipes.md). How items resolve their model names (D16 to D18, including the name lost by a model
defined twice) is in [item-derived-properties](item-derived-properties.md). Sibling specs:
[evolved-recipes](evolved-recipes.md), [fixing](fixing.md), [timed-actions](timed-actions.md), [sounds](sounds.md).

Evidence: golden runs above; E27 explore runs `20261103T180655Z-34c3c4` (mod `T33`: scripts `e27_models.txt`,
`e27b_models_second.txt`; probe `probes/scripts.lua`).

## Behaviour

A `model` block names a mesh, a texture and a shader and lists attachment points (where a held item sits in the hand,
where it sits on the ground). Items name models with `StaticModel`, `WorldStaticModel` and `WeaponSprite`; the
renderer loads the mesh and texture when it first draws the model. This spec covers what the scripts say and what Lua
reads back. Loading and drawing meshes belongs to the rendering steps.

## Inputs

All script files (item-scripts "Files and order"): 3848 stock model blocks in 3845 names (`generated/models_*.txt`,
`generated/models_isoobject*.txt`, and files under `generated/vehicles` and `generated/weapons`); 2359 attachment
blocks.

## Outputs

- The list `getScriptManager():getAllModelScripts()` and `getScriptManager():getModelScript(name)`, each element a model
  script with the getters of M10.

## Grammar of a model block

```
model <Name>
{
    mesh = <path>,  texture = <path>,  shader = <name>,  static = <boolean>,  scale = <number>,  ...
    attachment <Id>
    {
        bone = <bone name>,  offset = <x> <y> <z>,  rotate = <x> <y> <z>,  scale = <number>,
    }
}
```

M1. The block's name is the header text after the word `model` with every occurrence of that exact lowercase text
    removed, trimmed (E27: `Zzmodelz` is `Zzz`). The block is identified by module and name.
M2. (quirk Q028, Q032) Entries follow the generic block rules (craft-recipes P1): an entry is the text up to a comma; text after the last
    comma before a closing brace is dropped (E27 `ZzModLast`: `texture = ZzTexL` without a comma was lost); an entry
    is cut at its first `=`, key and value the trimmed texts before and after it. **Model-level keys compare ignoring
    case** (E27 `ZzModUpper`: `MESH`, `Scale`, `STATIC`, `Texture`, `Shader`). **Attachment keys are exact lowercase**:
    `Offset`, `BONE`, `Scale` in an attachment were ignored (E27 `ZzModAttCase`). Unknown keys are ignored. A repeated
    key: the last wins (E27 `ZzModRepeat`).
M3. The model keys:

| Key | Value | Effect |
|---|---|---|
| `mesh` | path text | `getMeshName`, as written; no check that the file exists (a missing mesh is only a logged warning when an item uses the model) |
| `texture` | path text | `getTextureName`; when never set or blank, `getTextureName` gives the mesh name (E27 `ZzModTextureBlank`, `ZzModTextureSpaces`, `ZzModLast`); with no mesh either, nothing (E27 `ZzModNoMesh`) |
| `shader` | name | `getShaderName`; when never set or blank the text `basicEffect` (E27 `ZzModEmptyShader`) |
| `static` | boolean | `isStatic`: true exactly when the text equals `true` ignoring case; default true (E27 `ZzModStaticWord`: `no` is false) |
| `scale` | decimal (32-bit float) | the model's scale, default 1; text that is not a number removes the model (E27 `ZzModBadScale`). No Lua view (source only) |
| `undoCoreScale` | boolean | when true the scale is multiplied by 0.6666667 after all keys are read (source only; no Lua view) |
| `invertX`, `postProcess`, `animationsMesh`, `cullFace`, `boneWeight` | see below | no Lua view: `invertX` true exactly when `true` ignoring case; `postProcess` text; `animationsMesh` text, blank means none; `cullFace` `Back`, `Front` or `None` ignoring case (other text leaves the default); `boneWeight` `<bone> <weight>` (two words, weight a number, 1 when it is not) adds an entry (source only) |
| `Enabled`, `DebugOnly` | text | as for every script kind (evolved-recipes E3): a disabled model is not in the list (E27 `ZzModDisabled` absent) |

M4. Attachments. Each child block whose first header word is exactly `attachment` defines one attachment; its id is the
    second header word. A block with no id removes the model (E27 `ZzModAttNoId`). The attachment keys are `bone`
    (text; empty text means none, E27 `ZzModAttBoneBlank`), `offset` and `rotate` (see M5) and `scale` (decimal,
    1 when it is not a number: E27 `ZzModBadAttScale`). Defaults: no bone, offset `0 0 0`, rotate `0 0 0`, scale 1.
    Attachments are read before the model's own keys. Attachments are listed in the order their ids first appear;
    an id that appears again (in the same block, a later definition of the model) changes the existing attachment key
    by key and keeps its place (E27 `ZzModFull`: `ZzA` defined twice: the second `offset` replaced the first and `bone`,
    `rotate` and `scale` of the first block stayed).
M5. `offset` and `rotate`: the value is cut at every single space character; the first three pieces must each be a
    decimal number (32-bit float), further pieces are ignored (E27 `ZzModExtraNumbers`). Fewer than three pieces, two
    spaces in a row, a tab instead of a space, or a piece that is not a number removes the model (E27
    `ZzModBadOffset`, `ZzModDoubleSpace`, `ZzModTabs`, `ZzModBadFloat`, `ZzModAttEq` where `3=4` is not a number).
M6. A model that fails to read (M3 `scale`, M4, M5) is removed and loading continues (E27: the seven such invented
    blocks `ZzModBadScale`, `ZzModBadOffset`, `ZzModDoubleSpace`, `ZzModTabs`, `ZzModBadFloat`, `ZzModAttNoId` and
    `ZzModAttEq` are absent from the list). Items that name a removed model are in the same position as items naming a model
    that does not exist (item-derived-properties D16).

### Defined again (data.models.parse.001)

M7. (quirk Q009) The same module and name defined again (same file, other files, mods; file order as for items): before the later
    definition is applied, the model's name, mesh, texture, shader, `static` (back to true), scale, `invertX`, cull
    face and bone weights are reset; the attachments, `postProcess` and `animationsMesh` are not. The later definition
    then applies as in M3 to M5 on top. The visible results (E27 `ZzModFull`, defined in two files, and `ZzModDup`, twice
    in one file): the mesh, texture, shader and `static` are those of the last definition only (the first definition's
    `static = false` and texture are gone), the attachments of every definition are kept and merged by id (M4),
    `getLoadedScriptBodyCount` counts every definition (two entries each), and `getFileName` is the file of the last
    definition. The model keeps its script name (`getScriptObjectName`) but loses `getName`, so `getFullType` reads
    `Base.null` (matches item-derived-properties D17; stock: `NecklaceLongSilverSapphire_Ground`, `Parcel_ExtraLarge`,
    `Parcel_Large`).
M8. `getFileName` is `media/scripts/` followed by the script file's path below the scripts folder, lowercase, for the
    file of the last definition (stock `media/scripts/generated/models_food.txt`; mod file `e27_models.txt` gives
    `media/scripts/e27_models.txt`, E27). All 3845 stock values reproduced.
M9. List order: `getAllModelScripts` lists the models in hash order (craft-recipes O1) of the names, modules in the order
    they were first met, N being the number of loaded model names of the module (a name defined twice counts once).
    Stock: all 3845 positions reproduced (`order` field of the golden).

## Lua view

M10. A model script: `getName` (nothing after M7), `getFullType` (`<module>.<name>`, `Base.null` after M7),
     `getMeshName`, `getTextureName` (M3), `getShaderName`, `isStatic`, `getFileName`, `getModelManagerKey` (unset at
     load), `getAttachmentCount`, `getAttachment(index)` (from 0), `getAttachmentById(id)`, and the script getters of
     every kind (`getScriptObjectName` = the written name, `getScriptObjectFullType` = `<module>.<name>` also after M7,
     `getScriptObjectType` `Model`, `getScriptVersion`, `getLoadedScriptBodyCount`, `getObsolete`, `isEnabled`,
     `isDebugOnly`). An attachment: `getId`, `getBone` (nothing when none), `getOffset()` and `getRotate()` (a vector with
     `x()`, `y()`, `z()`), `getScale`; the dump writes each attachment as `<id>|<bone or nil>|<offset x y z>|<rotate x y z>|<scale>` with
     every number as the 32-bit value to seven decimals (a negative zero without its sign: scripts that write `-0.0`
     give `0.0000000`).
M11. Script versions follow evolved-recipes E8 (reproduced for all 3845).

## Not specified

Loading the mesh and texture files, shader programs, the scale, mirroring, culling and post-processing settings (no Lua
view), animation meshes and bone weights, and the model manager cache. These belong to the rendering and animation steps.

## Randomness

None.

## Lua-visible API

Names and signatures only. Script manager: `getAllModelScripts()` (ordered list), `getModelScript(name)`. Model
script: getters of M10; `addAttachment(attachment)`, `removeAttachment(attachment | index)`, `addAttachmentAt(index,
attachment)`, `scaleAttachmentOffset(number)`, `setModelManagerKey(text)` (editing tools). Attachment: getters of M10,
`getCanAttach()`, `getZOffset()`, `isUpdateConstraint()` and their setters.

## Harness

Scenario `scripts_dump`, harness `data_scripts` (`tools/parity/data_scripts/`), kind `model`: every model's getters and
`extra:attachments`. Stock only; the experiment rules are checked by the E27 runs.
