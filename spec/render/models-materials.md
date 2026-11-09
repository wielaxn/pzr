# Model textures and materials: body, clothing, blood, dirt, hair, shaders

Ledger ids: anim.materials.body.001, anim.materials.compose.001, anim.materials.blood.001, anim.materials.hair.001, anim.materials.shader.001,
anim.materials.light.001, anim.materials.clothing.001
Tier: exact for the file facts and the shader arithmetic (the shader files are install data and are read as such); source only for the order in which
the layers are composed (no Lua call returns the composed texture; the screenshots of the client show the result: tier "screenshot" where named)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/models-materials.md". Related: [models-assembly](models-assembly.md) (which models a character wears),
[models-scene](models-scene.md) (depth, lighting, shadows in the frame), [clothing](../sim/clothing.md) (wetness, dirt and blood amounts as game state),
[clothing-outfits](../data/clothing-outfits.md), [hair-voice](../data/hair-voice.md).

Shader files (`media/shaders/*.vert|frag`, `util/*.glsl`) are runtime inputs of class A: a renderer reads them (or reimplements them from this spec) and
they are cited here by file name only. The composition code of the original is class E; the rules below are what it does, no names.

## Behaviour

A character is drawn with one body mesh and one mesh per piece of clothing, hair, beard and carried item, all with the same skeleton. The body mesh has
a **generated texture**: the skin texture, then dirt and blood layers per body part, then a cut-out so that skin shows only where no clothing covers
it. Each clothing mesh has its own texture too (the item's picture, tinted or hue-shifted, with decals, patches, dirt, blood and holes). Hair and beard
meshes use a hair texture multiplied by the hair colour. At draw time every mesh is lit by the lighting rules of MM14 and multiplied by its tint.

## Skin textures (tier exact)

MM1. Body skin files are `media/textures/Body/<name>.png`: `MaleBody01` to `MaleBody05`, `FemaleBody01` to `FemaleBody05`; the male name gets the letter
     `a` appended (`MaleBody01a`) when the character has body hair (a non-negative body hair value) and is not a zombie; zombie skins `M_ZedBody01` to
     `M_ZedBody04` and `F_ZedBody01` to `F_ZedBody04` each in `_level1`, `_level2`, `_level3` (rot stages); skeleton zombies `SkeletonBurned`,
     `Skeleton`, `SkeletonMuscle` (male and female the same); animals have their own files in the same folder (cows, bulls, deer, pigs, chickens and the
     rest: 70+ files). The skin index (0 to 4, or 0 to 3 for zombies) is stored in the character's visual and drawn uniformly at random when unset; the
     list index is clamped to the list. Source: data (the folder), class E (the naming, the `a` rule).
MM2. Zombie rot stage 1 to 3 picks the `_level` file. It is stored in the visual; when unset it is drawn from the world age in days `D`: with
     `t = (D - 20) / 70`, stage 1 has chance `100 + (S1 - 100) t` percent and stage 2 `10 + (S2 - 10) t` percent, stage 3 the rest, where `(S1, S2)` is
     `(20, 30)` before day 180 and `(0, 10)` from day 180; chances below 0 count as 0 and the roll is one uniform draw of 0 to 99 (so day 0 to 20 gives
     stage 1 always; day 90 gives 20 / 30 / 50 percent; from day 180 stage 1 never and stage 2 10 percent). Source: class E; **oracle at day 90**: the stock server with
     `TimeSinceApo` 4 (world age 90.08 days, `getWorld():getWorldAgeDays()`) drew 194, 303 and 503 of 1,000 for stages 1, 2 and 3 through the game's own call
     (`HumanVisual:pickRandomZombieRotStage()` on a script-made zombie, `tests/oracle/anim/rot_probe.lua`, run `20261108T044726Z-b1b455`): 19.4 / 30.3 / 50.3 percent against the
     rule's 20 / 30 / 50 (within one standard error each). **At day 180** (`TimeSinceApo` 7, world age 180.08 days; run `20261108T044958Z-8f3e94`): 0, 97 and 903 of 1,000, i.e. 0 / 9.7 / 90.3 percent against the rule's 0 / 10 / 90. **At day 30** (`TimeSinceApo` 2, world age 30.08 days; run `20261108T050752Z-1f6c97`): 882, 118 and 0 of 1,000, i.e. 88.2 / 11.8 / 0 percent against the rule's 88.5 / 11.5 / 0 (rule with `t = 0.144`). Three ages, the formula holds at all of them.
MM3. Skeleton zombies use the skeleton body mesh (male or female skeleton model script) instead of the human body mesh; other zombies use the same
     meshes as players. Source: class E.

## Clothing, mask folders and the cut-out of the skin (tier exact for the files)

MM4. A clothing item (`media/clothing/clothingItems/*.xml`, 1,795 files) names a male model and a female model (`m_MaleModel`, `m_FemaleModel`, a path
     under `media/models_X`, backslashes allowed), optional alternates (`m_AltMaleModel`, `m_AltFemaleModel`: 585), a list of texture choices
     (`textureChoices`) or base textures (`m_BaseTextures`: 689 files), `m_Static` (473 true, 1,322 false: a static model is attached to a bone,
     `m_AttachBone`, instead of being skinned: `Bip01_Head` 301, forearms 30 each, thighs 16 each, calves 15 each, pelvis 7, upper arms 6 each), the
     tint flags `m_AllowRandomTint` and `m_AllowRandomHue`, the `m_Masks` (which parts of the body this clothes covers: 781 files), the folder of mask
     textures `m_MasksFolder` (647 files) and `m_UnderlayMasksFolder` (112), the hat category `m_HatCategory` (272), `m_SpawnWith` (48: other items worn
     with it) and `m_DecalGroup` (21). The stock clothing items give **no shader name**, so they all use the default character shader (MM14). Source:
     data; shapes of the file in [clothing-outfits](../data/clothing-outfits.md).
MM5. **Body parts and masks.** The character mask has 16 parts numbered as the `m_Masks` lists write them: 0 Head, 1 Torso, 2 Pelvis, 3 LeftArm, 4
     LeftHand, 5 RightArm, 6 RightHand, 7 LeftLeg, 8 LeftFoot, 9 RightLeg, 10 RightFoot, 11 Dress, 12 Chest and 13 Waist (the two parts of Torso), 14 Belt and 15
     Crotch (the two parts of Pelvis). A part is visible unless some clothes hid it; Torso (Pelvis) counts as visible only when both its parts are. Each
     mask part has an image `<folder>/<Part>.png` (`Belt`, `Chest`, `Crotch`, `Dress`, `Head`, `LeftArm`, `LeftFoot`, `LeftHand`, `LeftLeg`, `Waist`,
     `RightArm`, `RightFoot`, `RightHand`, `RightLeg`, and `Mask`: 15 files in the default folder `media/textures/Body/Masks`) whose alpha says which texels of
     the skin texture belong to the part. Source: data (the files), class E (the numbering; all `m_Masks` values in the install are 0 to 15).
MM6. The 18 **blood body parts** (the names the Lua API uses: `Hand_L`, `Hand_R`, `ForeArm_L`, `ForeArm_R`, `UpperArm_L`, `UpperArm_R`, `Torso_Upper`,
     `Torso_Lower`, `Head`, `Neck`, `Groin`, `UpperLeg_L`, `UpperLeg_R`, `LowerLeg_L`, `LowerLeg_R`, `Foot_L`, `Foot_R`, `Back`) each have a blood mask image
     (`media/textures/BloodTextures/BloodMask*.png`: `HandL`, `HandR`, `LArmL`, `LArmR`, `UArmL`, `UArmR`, `Chest`, `Stomach`, `Head`, `Neck`, `Groin`, `ULegL`,
     `ULegR`, `LLegL`, `LLegR`, `FootL`, `FootR`, `Back`), a hole mask (`media/textures/HoleTextures`: the same 18 names; the folder also holds three overlay pictures) and three patch masks
     (`media/textures/patches/patches_<part>_sheet|denim|leather.png`, none for Head and Neck and the feet). Each blood body part belongs to the mask
     parts it lies on (Hand_L: LeftHand; the forearm and upper-arm parts: LeftArm; Torso_Upper: Chest; Torso_Lower: Waist; Head and Neck: Head;
     Groin: Crotch; UpperLeg: LeftLeg and Pelvis; LowerLeg: LeftLeg; Foot: LeftFoot; Back: Torso; right side alike). Source: data, class E.
MM7. **Composition of the body texture** (source only, outcome visible in screenshots): (1) start from the skin texture; (2) for each blood body part in
     index order, add the dirt layer then the blood layer of that part with the amounts stored in the visual; (3) cut the result with the **combined
     mask**: for every mask part that is visible (not hidden by any worn clothing, after the hide rules of models-assembly MA3), the texels of that part's
     mask image are kept, all other texels become transparent (the clothes' own textures show there instead). The mask folder is the folder of the
     innermost clothes that sets one (clothes whose folder says `none` hide nothing; hats use their own folder and hide nothing of the body); (4)
     texels of blood body parts that a worn clothing item has a hole over (and nothing else covers) are cut back in, so skin shows through the hole.
     Bodies of animals use the same step with the default folder and all parts visible. Source: class E.
MM8. **Clothing texture** (source only): the item's texture (`media/textures/<textureChoice>.png`) is used as it is when the item has no tint
     (white), no hue shift, no decal, no blood/dirt/patch/hole; otherwise a composed texture is made of: the base texture; the hue shift; the tint
     multiplied per channel; the decal picture drawn into a rectangle of the texture (shirt decals: 52 by 52 texels at (102, 118)); patches (basic sheet,
     denim, leather, per body part, at the stored amounts); then dirt and blood layers per body part (as for the body); holes cut by the hole masks. The
     client option "simple clothing textures" (client-options) skips the composed texture for zombies. Source: class E.
MM9. **Blood and dirt layers** (shader arithmetic, data): a layer is the overlay picture (`BloodOverlay.png`, `GrimeOverlay.png`) drawn through the
     part's mask image with intensity `i` in 0..1: with `a` the overlay's alpha and `m` the mask's alpha after the curve `1 - (1 - x)^3`, the layer's alpha is
     `fa = clamp(a' m' + m' * clamp(i - 1, 0, 0.6) - (1 - i), 0, 1) / i` with `a' = 1 - (1 - a)^3` (so `i = 1` gives the overlay as is), the colour is
     the overlay's colour premultiplied by `fa`, and for blood the red channel is set to 0.73 before (`bloodDark`). Intensity is clamped to 0..1; adding
     blood or dirt to the **head** darkens the hair and beard tint (MM12). Files: `overlayMask.frag`, `dirtMask.frag`. Source: data (shaders).
MM10. Blood and dirt on weapons use `BloodOverlayWeapon.png` with `BloodOverlayWeaponMask.png`, composed into the weapon's texture the same way when the client
      option for simple weapon textures is off. Source: data (files), class E.

MM8b. **Wounds, bandages and zombie damage are texture-only clothing items.** A clothing item whose male and female model names are blank has no mesh; its `m_BaseTextures` picture is drawn
      into the body's generated texture as one more layer (the texture creator's "no model instance" branch: the item is composed with the item's mask folder and tint like
      a mesh item, then applied onto the body texture, `modelInstance == null`). The stock set: 60 `Wound_*` items (bites, lacerations and scratches per body part, for the
      male and female body: pictures `media/textures/BodyDmg/<Male|Female>Body01_<bites|lacerations|scratches>_<part>.png`, 32 + 32 + 32 files for the two bodies), the
      `bandages` pictures (34), and 74 `ZedDmg_*` items for zombie injuries (62 pictures `M_ZedDmg_*`: bullet, shotgun, slash, skull, neck bite, missing nose, chin and ears).
      They are the character's **body visuals** (models-assembly MA6) and are added after the clothes. Source: data (counts of `check_assets.py`'s family), class E.

## Hair, beard and tinting

MM11. Hair and beard are separate skinned meshes chosen from `media/hairStyles/hairStyles.xml` and `beardStyles.xml` (model, texture, and for hair the
      alternate for each hat category, [hair-voice](../data/hair-voice.md)): the hair mesh is drawn when the head is visible (Head mask part visible) with
      the hat's alternate when a hat is worn; the beard mesh is drawn for male characters only, and not under a hat whose category contains `nobeard`;
      the mask (`MASK`) item hides no hair but selects its own beard alternate. Female characters have no beard. Source: class E.
MM12. The mesh is tinted by multiplying its texture by the hair colour (the visual's hair colour, the beard colour for the beard); blood or dirt on the
      head body part subtracts 0.022 from the red and 0.03 from the green and the blue tint of the hair and of the beard (never below 0) for each addition.
      Hue shift (clothes only) is a rotation of the hue of the texel in the HSV colour space by the stored `hue` fraction, with wrap-around in -1..1
      (`hueShift` in `util/hueShift.glsl`). Source: class E (amounts), data (hue shader).
MM13. Hair colour options, random hair, outfits and their colour tables are in [hair-voice](../data/hair-voice.md) and [clothing-outfits](../data/clothing-outfits.md).

## Shaders and lighting of a model (tier exact, from the shader files)

MM14. **Character shader** (`basicEffect.vert|frag`, and `basicEffect_static.vert` for static meshes; the same pair with `_instanced` for batched zombies):
      vertex stage: position and normal pass through the weighted sum of up to four palette matrices (60 in the palette), then the depth rule of
      models-scene MS6; fragment stage: texture texel `c` (discard when its alpha is below 0.01); optional hue shift by `HueChange` (when not 0);
      `lighting = min(1, sum over the five lights of (colour of the light * max(0, dot(n, unit direction of the light))) + ambient)` per channel; result colour is
      `Alpha * c.rgb * Tint * lighting`, alpha `Alpha * c.a` (premultiplied, drawn with the blend function source alpha / one minus source alpha). Uniforms:
      `Alpha` (the character's alpha, models-scene MS16), `TintColour` (the model instance's tint: hair colour, clothing tint, item tint), `HueChange`,
      `AmbientColour`, five light directions and colours. Source: data.
MM15. **Light inputs** (class E; these decide `AmbientColour` and the five lights): `AmbientColour = 0.45 * ambient` of the character (MM16); light `i`:
      its direction is the unit vector from the character to the light, turned by minus the character's rendered body angle about the vertical axis, with
      y and z swapped and x negated (so that it is in the model's frame); its colour is the light colour times `clamp(1 - distance / radius, 0, 1)`,
      clamped per channel; a light with no colour or radius 0 gives direction `(0,1,0)` and colour 0. An instance that ignores lighting (some worn
      items) gets ambient 1. With the debug option "no lighting" ambient is 1. Source: class E; the lit frames of run `char-g1` were inconclusive (models-scene MS-R).
MM16. **Ambient and light slots of a character** (class E): the ambient target is the colour of the character's square interpolated at the position in the square
      (the same interpolation as the floor light, [lighting](lighting.md)); when the character is higher than 0.2 above the floor of its level, it is
      blended toward the square above by `(z - floor(z) - 0.2) / 0.8`; the used ambient follows the target by a tenth of the remaining distance per frame
      (`(target - current) / (10 * multiplier)`, clamped between the two). Up to 4 lights of the square (room lights, lamps, torches, car lights) are
      tracked in five slots with fade in and fade out of `1 / (60 * multiplier)` per frame per channel (a vanished light fades out and is dropped below 0.01), the
      slots sorted fading-in first and then by distance. Position and strength per kind: a light of the room's own light switch (flag 1): at the character's
      position, one level up, colour 0.7 times; a mobile light (flag 2, a torch or car light) of another player: at the light's position, full colour (for a
      non-player character: red doubled); any other light source: at the middle of the square, colour 0.7 times. The player's own torch fills slot 2 when
      fewer than 4 lights are found: 0.5 in front of the player, 0.25 above the feet, white, radius 2. Slots 3 and 4 are the **sky fill** for characters outside
      or in a room: two lights at (-2,-2) and (+2,+2) squares from the character and 1 level above, colour = ambient times 1.7 divided by 4, radius 5000
      (a character indoors with no room gets none). Source: class E.
MM17. Fade and alpha of the model: the character's alpha (0 to 1) multiplies the whole model colour and alpha; a character with alpha under 0.01 is not
      drawn. See models-scene MS16. Source: data (shader), class E.
MM18. **Other shaders used for models**: `door` (map door models: skin of the door sprite, see [objects](objects.md) D2a), `tree`/`vboRenderer_Tree` (trees, not models),
      `outline` and `aim_outline_*` (silhouette outline of a highlighted character: a solid colour pass, a horizontal and a vertical blur, a blit; models-scene
      MS18), `imposter*` (zombies drawn to a small card texture and drawn as a billboard: a developer option, off in the stock settings), `animalEffect`
      (animal body shader; 80 lines: a skin shader with the same lighting and per-animal tint), `clothingEnvMap` (reflective clothes with an environment map),
      `vehicle`, `vehicle_multiuv`, `vehicle_norandom_multiuv`, `vehicle_noreflect`, `vehiclewheel` (vehicles, [models-vehicles](models-vehicles.md)). Source: data
      (the file list), class E (the use).

## Not covered

The exact filtering of the generated textures (mip-maps are off by default: option `modelTextureMipmaps`), the texture size of the generated character texture
(the size of the skin file), render-order inside the composer, the animal shader's arithmetic beyond MM14 (the file is install data), and
whether blood and dirt layer order matters visibly (dirt first, blood on top: MM7).

## Randomness

Skin index, rot stage, random tint and hue (`m_AllowRandomTint`, `m_AllowRandomHue`) and random decal and texture choice at outfit time are random draws
(uniform over the lists; [clothing-outfits](../data/clothing-outfits.md)). Statistical parity.

## Lua-visible API

`IsoGameCharacter:getVisual()`, `getItemVisuals(ItemVisuals)`, `HumanVisual:getSkinTexture()`, `getHairModel()`, `getBeardModel()`, `getHairColor()`, `getBeardColor()`,
`getBlood(BloodBodyPartType)`, `getDirt(BloodBodyPartType)`, `setBlood`, `setDirt`, `getBodyVisuals()`, `ItemVisual:getTint()`, `getBaseTexture`, `getTextureChoice`,
`getHole`, `getBlood`, `getDirt`, `addHole`, `BloodBodyPartType` (values as MM6), `BloodClothingType`, `IsoGameCharacter:addDirt`, `addLotsOfDirt`, `addVisualDamage`,
`addBodyVisualFromItemType`, `hasDirtyClothing`, `checkUpdateModelTextures`, `postUpdateModelTextures`. See [animation-api](animation-api.md).

## Harness

Data counts: the clothing XML counts of MM4 come from the scripts in `tests/oracle/anim/check_assets.py`. Pixels: render scenes `r_char_*` through
`tools/oracle/screens.py` (models-scene Harness).
