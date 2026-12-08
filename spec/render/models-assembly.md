# Character model assembly: body, clothes, hair, held and worn items, zombies, animals

Ledger ids: anim.assembly.body.001, anim.assembly.clothes.001, anim.assembly.hide.001, anim.assembly.hair.001, anim.assembly.held.001,
anim.assembly.attached.001, anim.assembly.zombie.001, anim.assembly.animal.001, anim.assembly.slots.001
Tier: exact for the data (hide matrix and models counted from the install); the assembly rules are **source only** (no Lua call lists the meshes of a
drawn character; the result is visible in screenshots and the visuals/item-visual API shows the inputs)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/models-assembly.md". Inputs and their draws: [clothing-outfits](../data/clothing-outfits.md),
[character-definitions](../data/character-definitions.md), [hair-voice](../data/hair-voice.md), [items on the floor](items-on-surfaces.md),
[models](../data/models.md). Textures of all these meshes: [models-materials](models-materials.md). Animals as game objects: [animals-farming](../sim/animals-farming.md).

## Behaviour

When a character comes within the view its model is built once from its **visual** (the data that says what it looks like: sex, skin, hair, beard,
body hair, wounds, clothes) and its worn and held items: a body mesh, then one mesh per visible piece of clothing, the hair and the beard, then the items
in its hands and the items attached to its body. The meshes share one skeleton and one pose, so they move together. The model is rebuilt when the
clothes or the equipment change, not every frame.

## Body

MA1. The body mesh of a person is the model script `MaleBody` or `FemaleBody` (`media/scripts/generated/models_characters.txt`; `mesh = Skinned/MaleBody`
     or `Skinned/FemaleBody`, `static = false`, `animationsMesh = Human`, with the 100+ attachment points of MA10); a skeleton zombie uses the
     skeleton male or female model script instead; an animal uses the model script named by its animal definition (MA17). The visual may force another
     model script by name. Source: class E, data (scripts).
MA2. The body mesh is drawn with the generated skin texture of [models-materials](models-materials.md) MM7. The mesh itself is never hidden: clothes hide
     body *texture*, not mesh. Source: class E.

## Clothes

MA3. Worn clothes are given as an ordered list of item visuals (the character's worn items, bottom layer first as the game orders them). A clothing item is
     skipped when **another worn item's body location hides it**: the body-location group `Human` (`media/lua/shared/NPCs/BodyLocations.lua`, run by the game's
     Lua) has 114 locations and a matrix of hide pairs (`setHideModel(a, b)`: 242 pairs, for example `JACKET` hides `LEFT_WRIST`, `RIGHT_WRIST`, `NECKLACE`,
     `NECKLACE_LONG`, `FANNY_PACK_FRONT` and `FANNY_PACK_BACK`; `FULL_SUIT` hides wrists, necklaces, fanny packs; `JACKET_HAT`, `JACKET_HAT_BULKY` and
     `SWEATER_HAT` also hide `EARS` and `EAR_TOP`) and alternates (`setAltModel(a, b)`: 107 calls, 105 distinct pairs in the oracle, for example `PANTS`, `PANTS_EXTRA` and `BOILERSUIT` make
     shin items (`CALF_LEFT`, `CALF_RIGHT`) use their alternate model; `JACKET` and `JACKET_SUIT` make forearm items use the alternate; hooded jackets make a
     mask use the alternate). Locations that exclude each other (397 `setExclusive` calls; the oracle answers 750 true results over all ordered pairs, because the exclusion is stored both ways) cannot be worn together, so they never meet here. Oracle run `20261108T051828Z-0716f6` (probe `tests/oracle/anim/bodyloc_probe.lua`) measured 114 locations, 242 hide pairs, 105 alt pairs, 3 multi-item locations and an attached-item group `Human` of 53 locations (name to attachment-bone name list in the run output). An item's
     location comes from its item script. The engine does not hard-code the matrix: it runs this Lua and answers `isHideModel(a, b)` and `isAltModel(a, b)`
     of the group object. Source: data (the Lua file, counted by `tests/oracle/anim/check_assets.py`), class E (the use).
MA4. For each visible clothing item (in reverse of the list order, from the last to the first): the file is the male or the female model of its clothing
     item (the alternate model when MA3 says so and the item has one); a blank model name means the item has only a texture layer (no mesh). Names are
     lower-cased, backslashes become forward slashes. The texture is the visual's texture choice (a random pick among the item's `textureChoices` made when the
     visual was created), the tint is the visual's tint, the shader is the item's. If the item has an attach bone the model is a **static** mesh attached to
     that bone (glasses, earrings, belts on the pelvis, bracers on forearms, caps on the head: 301 of 1,795 stock clothing items attach to the head, 141
     to other bones), otherwise a **skinned** mesh sharing the body skeleton. Source: class E, data (counts).
MA5. A clothing mesh that cannot be built yet (its file or texture is not loaded) is skipped; the character shows what it has until the missing model
     arrives. Source: class E.
MA6. **Body visuals**: the character's own body visual list (`BODY_VISUALS`: wounds and zombie damage that the game adds to the visual, `getBodyVisuals`, `addBodyVisualFromItemType`) is added after the clothes
     for the mesh list (MA8), and its pictures are put into the body's generated texture **before** the worn items' pictures (models-materials MM25). They are clothing items with a texture and no mesh (blank model) or with a mesh.
     The worn items at the `BANDAGE`, `WOUND`, `BELLY_BUTTON` and `MAKE_UP_*` locations are ordinary worn items (MA3), not body visuals: texture-only ones add a layer to the body texture in worn-list order (make-up: models-materials MM19 to MM30). Source: class E; oracle (MM25).
MA7. **Hair and beard**: added first, only when the **Head** part of the combined clothing mask is visible (a full-head cover hides hair). A woman gets her
     female hair style; a man his male hair style and, as a second mesh, his beard style. The hair style is replaced by the alternate for the hat's category
     when a hat is worn (hair styles list an alternate per hat category: hairStyles.xml, [hair-voice](../data/hair-voice.md)); an item at location `MASK`
     decides the beard the same way; a beard is not drawn under a hat whose category contains `nobeard`. The hair mesh uses the style's model and texture and
     the visual's hair colour as tint, the beard the beard colour (MM11 to MM12). A style whose model or texture is missing draws nothing. Source: class E. Stock pictures of 2026-11-21 ([clothing-layers](clothing-layers.md), CL8): cap, bandana mask, both, full and face balaclavas on a bearded man agree with this.
MA8. **Order of the meshes.** Every new mesh is put at the front of the character's mesh list, so after the build the list reads: body visuals (last added
     first), clothes (first worn first), beard, hair. Meshes are drawn in list order, all with depth test on; alpha blending applies (MS9), so the order only
     matters where textures are translucent. Source: class E.
MA9. Static clothing meshes follow their bone's pose; the item's own model-script attachment, if any, offsets them (models-formats MF12). Source: class E.

Which garment is drawn or cut where two overlap, the folders of the mask pictures, hats, bags and attached items under a jacket: [clothing-layers](clothing-layers.md) (CL1 to CL13).

## Items

MA10. **Attachment points of the body.** The two body model scripts carry 100+ named attachments (e.g. `bighikingbagrighthand` on `Bip01_R_Hand`,
      `walkie_belt_right` and `meatcleaver_left` on `Bip01_Pelvis`, belts, holsters, back and shoulder positions). A worn or hand-held item's model is placed
      by finding the attachment of the item's chosen name on the character (see MA13). Source: data.
MA11. **Attached (worn-on-the-outside) items.** The items the character wears in the game's "attached items" slots (belts, holsters, back-carried
      weapons, bags on a hook: the slot list comes from `media/lua/shared/NPCs/AttachedLocations.lua`, each slot has an attachment name) are drawn with the item's
      **static model** (the world static model of the item script) attached at the slot's attachment name. The mesh is skipped when a worn clothing item hides
      that location (MA3, the location named by the attachment name). A weapon in a slot gets its weapon-part models (scopes, slings, magazines: the
      `modelWeaponPart` entries whose part is installed) and, unless the client option for simple weapon textures is on, a composed texture with its blood.
      An item that needs a composed texture (a non-white colour, or a container with a fluid in it) gets one. Source: class E.
MA12. **Hands.** The primary-hand item hangs on the bone `Bip01_Prop1` and the secondary-hand item on `Bip01_Prop2`; the same item in both hands is drawn once.
      A hand item is drawn only when: it is a weapon, or the equipped-item has a "replacement" (a worn-item-in-hand picture such as a held bag, which is drawn
      as a clothing mesh masked by the animation), or the hand models are overridden (a timed action's own props, an override name on the character) and the
      item has a static model. A drink or fuel container more than half full uses the model script named `<world static model>_Fluid` when it exists. Weapon
      hand models get weapon parts and the weapon texture (MA11). Source: class E.
MA13. **Hiding the hand items.** Not drawn: when the character's "hide weapon model" flag is on (both hands), when the animation holds the flag variable
      `hideEquippedHandR` or `hideEquippedHandL` for that hand (animation-state AS20, `FlagWhileAlive`: 20 stock nodes each, e.g. while the arm is busy), and for
      the player when the game's null-override flag is set. Source: class E; data (nodes).
MA14. **Mask variable.** A hand item that is a bag or a held clothing item uses the animation mask: the character's `RightHandMask`/`LeftHandMask` variable names
      which attachment the item sits on (hand, back, belt) and the item's mesh is drawn at that attachment by the animation set (for example the stock
      backpack nodes switch between hand and back). Source: class E.
MA15. Muzzle flash: a firearm in the primary hand gets a short-lived muzzle-flash model at its muzzle attachment while it fires. Source: class E.
MA16. When the equipment or clothes change, the lists are rebuilt: the old hand and attached models are released, the visual re-read, and the textures
      regenerated; this happens on the next frame after the change (`resetModelNextFrame`) and not in the middle of a frame. Source: class E.

## Zombies and corpses

MA17. A zombie is dressed like a person: an outfit name from the zombie-zone tables gives its clothes, sex, skin, hair, beard and body hair when it is made;
      the body is the person body (MA1), its skin comes from the zombie rot-stage tables of MM1 and MM2, or the skeleton model for the skeleton option. All zombies
      share the skeleton and animation clips of the `Zombie` clip set; the renderer applies no per-zombie scale (only animals have a final scale factor, MA19). Zombies are drawn in the same pass as people with the
      same shader; batched drawing of many identical models ("instancing") is a developer option, off in the stock settings. Source: class E; the zombie
      population and outfit tables are in [zombie-population](../sim/zombie-population.md).
MA18. A **corpse** (the body of a dead character or animal lying on a square) is a model too: the dead body is posed once (the last frame of its death
      animation, or the ragdoll pose when a ragdoll ended) and drawn through the body atlas (a sheet of pre-rendered bodies) or into its chunk's picture with
      the same depth formula (models-scene MS2, MS21). A corpse keeps the clothes it had. Source: class E.

## Animals

MA19. The body mesh of an animal is the `bodyModel` (alive) or `bodyModelSkel` (skeleton / carcass states) of its animal definition (shipped Lua:
      `media/lua/shared/Definitions/animal/*.lua`, 30 definitions) with the texture of its breed (`textureMale`, `textureSkeleton`, `textureSkinned` and the
      like, files in `media/textures/Body`) and the animation set `animset` (animation-state AS1). Mesh and clip pairing: `animationsMesh` scripts (animation-clips AC6).
      The model is scaled by the animal's **size** (`minSize` to `maxSize` of the definition, growing with age, drawn through the shader's final-scale factor)
      so a larger animal is a larger mesh, with its shadow scaled alike. Animals have no clothes, hair or items. Source: class E, data (definitions).
MA20. **Shadow of an animal**: the definition's `shadoww`, `shadowfm`, `shadowbm` (half width, forward and backward extents in squares for size 1;
      cow 1/3/2, doe and buck 0.7/1.5/1.5, ewe and ram 0.5/1.5/1.5, lamb 0.3/0.8/0.8, hen 0.4/0.5/0.5, mouse and rat 0.2/0.2/0.2, ...) replace the human
      default of models-scene MS13; they are multiplied by the size. Source: data (definitions), class E.

## Other model users that are not characters

MA21. A **mannequin** object draws its mannequin model script (`media/scripts/generated/mannequin*`, 30 mannequin scripts: model, texture, pose)
      with the posed animation named by the pose (clip `Bob_Mannequin01` ... `Kate_Mannequin03`) and the clothes put on it. Source: data, class E.
MA22. A vehicle driver and passengers are character models drawn with the vehicle's seat transform ([models-vehicles](models-vehicles.md) MV12).

## Slots, limits and caching

MA23. Each drawn character occupies a **model slot**; a slot is reused when its character goes out of the view and its last frame has been rendered
      (it is reset after the render). There is no fixed upper limit on slots in the stock game: a new slot is added when none is free. The number of drawn
      zombies is bounded by what the zombie population puts in view, not by the renderer. Source: class E (the model slot list grows); the zombie count of a
      scene is a gameplay setting ([zombie-population](../sim/zombie-population.md)).

## Not covered

The exact layering of texture overlays for each clothing type, the many `ItemReplacement` bag cases beyond MA14, item-in-hand poses for crafting
(each timed action sets its own props), Rust-visible editor tools, and how mods add body locations (the Lua API above).

## Randomness

Clothing texture choice, tint, hue, hair and beard, body hair, skin index and rot stage are random draws at creation (distributions in the data specs).

## Lua-visible API

`BodyLocations.getGroup("Human")` with `getOrCreateLocation`, `setExclusive`, `setHideModel`, `setAltModel`, `isHideModel`, `isAltModel`, `getLocation`;
`AttachedLocations.getGroup("Human")` (the attached-item slots), `IsoGameCharacter:getWornItems()`, `setWornItem`, `getAttachedItems()`, `setAttachedItem`,
`getPrimaryHandItem()`, `getSecondaryHandItem()`, `setHideWeaponModel(bool)`, `isHideWeaponModel()`, `resetEquippedHandsModels()`, `resetModel()`,
`IsoGameCharacter:getVisual()`, `HumanVisual`, `ItemVisual(s)`, `ClothingItem` (the script of a worn item: getters of the file in MM4), `IsoMannequin`.

## Harness

`tests/oracle/anim/check_assets.py` for the data counts. A renderer test builds the mesh list of a scripted outfit and compares with the
screenshot of the stock client placed in the same outfit (models-scene Harness, scene `r_char_lit_*`).
