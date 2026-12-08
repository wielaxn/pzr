# Model textures and materials: body, clothing, blood, dirt, hair, shaders

Ledger ids: anim.materials.body.001, anim.materials.compose.001, anim.materials.blood.001, anim.materials.hair.001, anim.materials.shader.001,
anim.materials.light.001, anim.materials.clothing.001, anim.materials.makeup.001 to anim.materials.makeup.005
Tier: exact for the file facts and the shader arithmetic (the shader files are install data and are read as such); source only for the order in which
the layers are composed (no Lua call returns the composed texture; the screenshots of the client show the result: tier "screenshot" where named; make-up, MM19 to MM30: measured on stock frames)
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
     tint flags `m_AllowRandomTint` and `m_AllowRandomHue`, the `m_Masks` (which parts of the body this clothes covers: 781 entries in 202 files), the folder of mask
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
     mask image are kept, all other texels become transparent (the clothes' own textures show there instead). The mask folder is the underlay folder
     (`m_UnderlayMasksFolder`) of the innermost clothes that names a non-default one; every item's cover list counts whatever its own folder says, and the hats list no part;
     the rules for the covered garments' own textures are in [clothing-layers](clothing-layers.md) CL1 to CL6; (4)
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
      They are the character's **body visuals** (models-assembly MA6) when the game adds them to the visual (wounds, zombie damage); the same kind of item can also be worn (the bandage, wound, belt, belly-button, make-up and damage body locations are worn locations). Body visuals are drawn into the body texture **before** the worn texture-only items, so a worn make-up is over them and a worn damage item is over a make-up (MM25). Source: data (counts of `check_assets.py`'s family), class E, oracle (MM25).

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

## Make-up (texture-only worn items on the face)

Make-up is not a feature of its own in the renderer: it is a worn clothing item with no mesh (MM8b), worn at one of four make-up body locations, whose
picture is one more layer of the body's generated texture. The rules below say what the items are (data), who wears them (data and the outfit
oracle), and how the picture gets onto the face (the stock frames of `tests/oracle/appearance/probes/makeup_face.lua`, the order and mask rules from class E).

MM19. **The items** (tier exact, data). `media/clothing/clothingItems/MakeUp_*.xml`: 28 files, all with blank male and female model names, no tint or
      hue flag, no mask list, no shader and one `m_BaseTextures` entry (the 28th, `MakeUp_RedLipStick`, has none and no item script: it is never worn).
      The 27 item scripts (`media/scripts/generated/items/clothing.txt`, `MakeUp_*`, `ItemType = base:clothing`, `DisplayCategory = Appearance`,
      `hidden = true`, no `ClothingItem` flags beyond the file name) sit at one of four body locations of the `Human` group: `base:makeup_fullface` (7),
      `base:makeup_eyes` (7), `base:makeup_eyesshadow` (7) and `base:makeup_lips` (6). Pictures: `media/textures/Body/MakeUp/<name>.png`, all 256 by 256
      texels, in the **layout of the skin textures** (the same texels as `MaleBody01.png` and `FemaleBody01.png`), RGBA with straight (not premultiplied) alpha;
      the file text names them with backslashes and lower case (`body\makeup\makeup_0015_lipstickred`; the install's folders are `Body/MakeUp`: the lookup
      ignores case, I7 of [clothing-outfits](../data/clothing-outfits.md)). The text of `MakeUp_CamoFullFace1.xml` ends in a space and so does its picture's
      file name (`makeup_0006_camo .png`): the name is kept exactly (X3) and the file is found. Every picture lies **inside the Head part of the body mask**
      (the opaque area of `Masks/Head.png`: 7,832 texels in x 46 to 208, y 0 to 75; every non-transparent texel of every make-up picture is inside it) and
      over skin texels that are opaque in both sexes' skin pictures. Lists (item, location, picture, texels with alpha above 0, bounding box x0 y0 x1 y1):

      | Location | Item and picture | Texels | Box |
      |---|---|---|---|
      | fullface | `MakeUp_CamoFullFace1` `0006_camo ` / `CamoFullFace2` `0007_camo2` | 901 / 611 | 109 23 146 56 / 110 21 146 55 |
      | fullface | `BraveHeart` `0010_braveheart` / `ClownFace1` `0011_clown1` / `ClownFace2` `0012_clown2` | 1258 / 639 / 1266 | 111 17 147 57 / 111 18 147 56 / 111 17 147 57 |
      | fullface | `SkullFace1` `0013_skull1` / `SkullFace2` `0014_skull2` | 1074 / 1080 | 110 20 144 56 / 110 20 144 57 |
      | eyes | `Crow` `0001_crow` / `RedStripes1` `0003_redstripes` / `RedStripes2` `0002_redstripes2` | 239 / 108 / 152 | 115 30 140 47 / 119 24 136 47 / 114 37 141 54 |
      | eyes | `CamoEyes1` `0005_camo3` / `CamoEyes2` `0004_camo4` / `CamoStripes` `0008_stripes` / `Football` `0009_football` | 182 / 234 / 183 / 56 | 112 36 142 47 / 112 35 143 51 / 114 36 141 48 / 117 37 138 40 |
      | eyesshadow | `EyesShadow` + `White`, `LightBlue`, `Blue`, `Red`, `Pink`, `Green`, `Yellow`: `0015_eyeshadow<colour>` | 77 each (the same alpha) | 117 30 137 35 |
      | lips | `Lips` + `Red`, `LightBlue`, `Blue`, `Black`, `Green`, `Pink`: `0015_lipstick<colour>` | 29 each (the same alpha) | 124 45 131 48 |

      Three more pictures lie in the folder and no item names them (`LipStick.png`, `RedNails.png`, `makeup_0015_lipstick.png`). Source: data (the files, counted by
      `tests/oracle/appearance/check_makeup.py` and the probe `makeup_data.lua`, run `20261111T052943Z-01bcd8`: location, `hasModel` false, one base texture, tint and hue flags false for 26 items).
MM20. **Who wears make-up** (tier: data, oracle). (a) **Outfits** (`media/clothing/clothing.xml`; the items are named by guid): 18 outfit entries of 14 names name make-up
      items, and wear them by the ordinary rules O2 to O6 of [clothing-outfits](../data/clothing-outfits.md) (probability of the reference, equal chance among
      the item and its subitems, the item inserted by location order): male and female `CostumeScarecrow` (a clown face one time in five each: 758 and 837 of 4,000,
      767 and 791 female), `CostumeWildWestClown` (one of the two clown faces always), `Goth`
      (a make-up reference of probability 0.3 among `Crow`, `RedStripes1`, `RedStripes2`, `SkullFace1` and for women `SkullFace2`, and one of 0.3 for men (0.5 women) with `LipsBlack`, women also `LipsRed`),
      `Punk` (men: `Football` at 0.1; women: a reference of 0.5 among the seven eye shadows, `Football`, `RedStripes1`, `RedStripes2`, and one of 0.5 among six lipsticks),
      male `ArmorTest_Bone` (`SkullFace1` at one half), male `Football_Black`, `Football_Gold`, `Football_White` (`Football`, always), and the women `CostumeWildWestFancy`, `Jackie_Jaye`, `Joan`, `Kirsty_Kormick`
      (`LipsRed`, always), `Gaudy` (`LipsRed` at 0.5) and `TutorialMom` (`EyesShadowGreen` and `LipsRed`, always). Measured with 4,000 dressings of each (`makeup_data.lua`,
      run `20261111T052943Z-01bcd8`): `Football_*` 4000 of 4000, `Joan`, `Jackie_Jaye`, `Kirsty_Kormick`, `CostumeWildWestFancy` `LipsRed` 4000, `TutorialMom` both 4000, `Gaudy` 2034 (0.5),
      `Punk` men 379 (0.1), `Punk` women 3028 with at least one item (972 none: 0.25 for neither of two independent halves), 1996 with an eye or face item (the seven eye shadows 172 to 217 each, `Football` 203, `RedStripes1` 213,
      `RedStripes2` 211) and 2038 with a lipstick (six colours 310 to 348 each), `Goth` men 1199 with a `Crow`, `RedStripes` or `SkullFace1` item (295, 299, 314, 291; 0.3) and 1214 with `LipsBlack` (0.3), women 1224 with an eye or face item and 1991 with a lipstick
      (`LipsBlack` 1000, `LipsRed` 991; 0.5), `CostumeScarecrow` 758 `ClownFace1` and 837 `ClownFace2` of 4,000 (men; women 767 and 791: one choice in five each) and `CostumeWildWestClown` a clown face always (1981 and 2019). The items of an outfit are independent of each other,
      so a `Goth` or `Punk` face can wear two or three. A zombie wears what the outfit it was made with
      gave (the zombie spawn rules: [zombie-population](../sim/zombie-population.md)); none of the other 391 of the 409 outfit entries names a make-up item (the first dressing of the stock survivor `Generic01` gave none in 4,000 for either sex).
      (b) **The player**, through the interface: the make-up window and the timed action of the shipped Lua (`ISMakeUpUI`, `ISApplyMakeUp`, run unmodified) make the item with `instanceItem`, put it at
      its body location with `setWornItem` (the item at that location before goes), keep it in the inventory and spend one use of the cosmetic (`Lipstick` makeup type `Lips`, `MakeupEyeshadow` `Eyes`,
      `MakeupFoundation` `Foundation`: three drainable items of 5 uses each, `UseDelta` 0.2, the type read with `InventoryItem:getMakeUpType()`); the washing action removes all four. The table `MakeUpDefinitions`
      (global of `shared/Definitions/MakeUpDefinitions.lua`: `categories` with `name`, `avatarZoom`, `avatarYOffset`, `avatarXOffset`, and `makeup` entries with `name`, `category`, `item` and the set `makeuptypes`:
      27 entries, 7 `FullFace`, 7 `Eyes`, 7 `EyesShadow`, 6 `Lips`) is Lua data the engine only runs. (c) **Nothing else**: no character-creation choice, no random make-up independent of an outfit, no survivor or NPC rule: the shipped Lua
      and the engine name make-up in no other place (searched in both, class E read below).
MM21. **The locations** (tier exact, oracle `makeup_data.lua`). The four make-up locations are numbers 5 to 8 of the 114 of the `Human` group, after bandage (0), wound (1), belt extra (2), belt (3) and belly button (4) and
      before mask (9), mask eyes, mask full, the underwear and everything that is worn over the body. None of them is a multi-item location, none hides, makes an alternate of or excludes another
      location or is hidden by one (0 pairs of 114 by 114 in both directions), so a character can wear one make-up item at each of the four at once and nothing worn hides it from the list. The worn list is ordered
      by location number (clothing W1), so make-up comes after the bandage, wound, belt and belly-button items and before every other worn item (samples: `Belt2 > MakeUp_Football > Earring... > Tshirt...`).

MM22. **The picture is drawn into the head's part of the body texture** (tier: measured on the stock frames, the texel layout from data). A worn make-up item adds nothing to the mesh list; its base texture
      (the only entry of `m_BaseTextures`: a texture-only item shows its base texture, not a texture choice) is drawn into the character's generated texture over the same texels, so it lands on the face of the body mesh and
      follows every pose and facing. Frames `mk_se_*` of the stock at the largest zoom-in (zoom factor 0.25, the world paused, lighting off, the head bald, a 1280 by 720 window; female body, front view, `makeup-20261111T054442Z-8c90b3`): each of the 27
      single pictures changes pixels only inside one box, x 612 to 669 and y 155 to 216 at that zoom (the face; 0 changed pixels elsewhere on the character, 0 to 7 of 85,000 outside it from the frame's own noise): lips 99 pixels
      (x 632 to 650, y 203 to 210, the six colours 99 to 101), eye shadows 205 to 223 (x 617 to 664, y 173 to 186), `Crow` 608, `RedStripes1` 376, `RedStripes2` 321, `CamoEyes1` 401, `CamoEyes2` 533, `CamoStripes` 529, `Football` 228, `ClownFace1` 1046,
      `ClownFace2` 2202, `BraveHeart` 2226, `CamoFullFace1` 1660, `CamoFullFace2` 1257, `SkullFace1` 2129, `SkullFace2` 2135 (a pixel counts as changed when a channel differs by more than 3 of 255 from the frame with no make-up). In the east view the
      full-face pictures wrap onto the side of the head (`ClownFace1` 861 pixels x 623 to 670; the lips 42 pixels at the mouth's corner), as the texels do on the mesh. The same pictures appear on the male body (skin `MaleBody01`, `ClownFace1` 827 pixels, `Crow` 584,
      `EyesShadowBlue` 161, `SkullFace2` 2,059, x 612 to 670): one picture serves both bodies because the head texels are the same (an opaque skin under every texel of every picture in both skin files).
MM23. **The blend** (tier: measured, exact for an opaque skin). The picture is drawn with the usual straight-alpha source-over blend: the new texel colour is `picture.rgb * a + below.rgb * (1 - a)` and the new alpha `a + below.a * (1 - a)`, `a` the picture's alpha
      (the combiner draws with the factors source alpha and one minus source alpha for colour, one and one minus source alpha for alpha). No tint, no hue shift (white tint and zero hue: the 27 items allow neither), no decal, no blood, dirt, hole or patch of its own: the picture is used as it is. Over the head's skin
      (alpha 1 everywhere under every picture) this is the ordinary over operator. Measured on the six lipsticks (same alpha, six colours): with the fraction `a` fitted per pixel, the change of every changed pixel lies on the line from the pixel without make-up toward the picture's colour,
      mean residual 3.3 to 4.5 of 255 over the six colours, against 4.0 to 12.3 for a multiply blend (`check_makeup.py`, frames of run `makeup-20261111T054145Z-f164a5`); fractions 0 to 1 (1.1 at the edges, filtering); a multiply or additive law does not fit. Where the texture below has alpha under 1
      (outside the visible parts) the stock's result is not the over operator (it keeps the colour weighted by `a`); no make-up texel is there.
MM24. **Which parts it is drawn through** (tier: source only for the rule, measured for the usual case). A worn texture-only item is drawn through the mask images (MM5) of the body parts that no item **worn after it in the worn list** hides, in the mask folder in effect at its place in the list
      (the underlay folder of the nearest item worn after it that names a non-default one, else the default folder; an item whose own folder text is `none` or a hat folder is drawn through all parts: [clothing-layers](clothing-layers.md) CL4). Make-up sits early in the list (MM21), so every garment with a mask list that is worn over the face takes part; of the 1,795 stock items only the hazmat suit lists the Head part (number 0), so it is the only stock item
      that removes a make-up from the texture; the suit's own mesh covers the head completely, so the stock frames cannot show it (`se_face_hazmat` equals `se_hazmat_only`; question `anim.materials.makeup.hidehead.001`). No other stock item hides the Head part, so in the stock a make-up
      is always drawn through the whole Head mask, which contains every texel of every picture (MM19). Items whose mask lists name arms, hands, legs, feet, chest, waist, belt, crotch or dress do not touch it.
MM25. **Order of the layers** (tier: measured; the order of the lists is source). The body's generated texture is built in this order: (1) the skin, then for each blood body part its dirt and then its blood layer, cut to the visible parts (MM7); (2) the **body visuals** (wounds, zombie damage: `getBodyVisuals`) in
      list order; (3) the worn texture-only items in worn-list order, that is by location number (MM21): bandage, wound, belt extra, belt and belly button items first, then the four make-up locations (full face, eyes, eye shadow, lips), then any texture-only item at a later location (the zombie-damage location is the last of the 114). Later layers are over earlier ones.
      Consequences, all measured on the stock frames: (a) make-up is over the skin's dirt and blood on the head (a full clown face over a head with blood 1.0 or dirt 1.0: where the picture is strong the frame equals the frame of the picture alone, mean difference 15.5 and 12.5 of 255, against 37.0 and 42.7 from the stained head alone; 206 and 54 pixels);
      (b) among the four locations the later location is on top: lips over a full face (74 pixels: error of the model "lips over face" 9.1 levels against 59.3 for "face alone"), eyes over a full face (405 pixels: 4.9 against 71.6), eye shadow over a full face (106 pixels: 21.4 against 48.8) and eye shadow over eyes (155 pixels: 21.4 against 33.5; the
      two dark pictures differ little, the smaller error is the evidence); (c) **body visuals are under make-up**: skull-damage picture under a clown face: where the two overlap the frame equals the make-up alone (173 pixels: mean difference 0.1 of 255 from the make-up alone, 131.0 from the damage alone), under an eye shadow 51 pixels 0.1 against 92.8, a mouth-damage picture under the lips 103 pixels 18.8 against 29.9 (the pictures are translucent at their edges) and under the clown face 109 pixels 21.3 against 62.7; (d) a damage picture **worn as an item at the damage location** (after the make-up locations) is over the make-up: mouth damage over lips 103 pixels, 14.4 from the frame of the damage alone against 36.7 from the make-up alone, over the clown face 109 pixels 24.8 against 71.1 (frames of run `makeup_layers-20261111T055045Z-932d4f`, the only frames with the body visuals and worn items kept apart; `plain` states equal the clean base: 0 changed pixels).
      The mesh layers are not part of this order: hair, glasses, masks and hats are meshes drawn over the finished body texture (MA8), so they cover the face picture where they are (frames `hair_clown` against `hair_only`: the hair mesh covers part of the forehead and one eye's make-up; `face_bandana`: the bandana mesh covers the lower face and the eye shadow stays;
      `shadow_glasses`: the glasses' mesh is over the shadow; `face_hat`: the skull face shows below the hat).
MM26. **Rebuild.** The body's texture is made again when the worn list or a body visual changes (MA16); the make-up appears in the next picture the model is rebuilt for. In the stock frames a paused world kept the old texture after `resetModelNextFrame` (20 frames) and rebuilt at once after `resetModel`, so the rebuild
      is tied to the model reset and not to the world update; an implementation rebuilds the body texture for any change of the worn list at the next frame.
MM27. **Items and the Lua** (tier: data, oracle). `setWornItem(location, item)` at a make-up location replaces the item of that location (the four are single-item locations, MM21); items at different make-up locations stay together (frames `all4`: four pictures at once); `removeWornItem(item)` takes it off; `instanceItem("Base.MakeUp_LipsRed")` makes the item
      (`getBodyLocation()` is `base:makeup_lips`, `getType()` `MakeUp_LipsRed`, `getMakeUpType()` nil: the type belongs to the three cosmetics). The item's asset allows no random tint and no random hue (white tint, no hue shift) and has one base texture. Make-up items are not shown in item lists (`hidden`). What the shipped Lua does with them: MM20.
MM28. **Other bodies** (tier: source only, open). The picture is drawn for every human body (any skin texture of the sex's list and both sexes: measured for the two default skins) when the character's worn list holds it, zombies included; whether it also lands correctly on the skeleton zombie skins
      (a different picture) and on a zombie with the "simple clothing textures" option on (the option skips decals, blood, dirt, patches and holes of items, not their picture) was not measured: `anim.materials.makeup.skeleton.001`. Animals have no worn list.
MM29. **Light.** The frames above are with the lighting off, so the colour of a pixel is the texel (MM14 with ambient 1); the make-up is part of the texture and is lit like it (`anim.materials.makeup.lit.001`).
MM30. **What an implementation needs, in one place.** (1) Read the worn list of the character (from an outfit, the interface Lua or a script) and the body visuals; (2) for each worn item with no mesh draw its base texture into the body texture in the order MM25 through the parts MM24; (3) draw the body visuals first;
      (4) meshes as MA4 to MA8; (5) rebuild at the next frame after a change. No tables of make-up in the engine: the choice of what to wear comes from the outfit data or the shipped interface Lua.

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
`addBodyVisualFromItemType`, `removeBodyVisualFromItemType`, `getBodyVisuals():size()/clear()`, `hasDirtyClothing`, `checkUpdateModelTextures`, `postUpdateModelTextures`, `resetModel`, `resetModelNextFrame`; for make-up: `instanceItem`, `IsoGameCharacter:setWornItem`, `getWornItem`, `getWornItems`, `removeWornItem`, `clearWornItems`, `InventoryItem:getBodyLocation`, `getMakeUpType`, `ItemBodyLocation.MAKE_UP_FULL_FACE`, `MAKE_UP_EYES`, `MAKE_UP_EYES_SHADOW`, `MAKE_UP_LIPS`, the global table `MakeUpDefinitions`. See [animation-api](animation-api.md).

## Harness

Data counts: the clothing XML counts of MM4 come from the scripts in `tests/oracle/anim/check_assets.py`. Pixels: render scenes `r_char_*` through
`tools/oracle/screens.py` (models-scene Harness). Make-up: `tests/oracle/appearance/probes/makeup_data.lua` (server explore run through `run_makeup.py`: items, locations, outfit counts) and the client scripts
`makeup_face.lua` and `makeup_layers.lua` (the stock client in a paused world through `tools/oracle/client_motion.py`, `--debug`; frames in `.local/golden/makeup/`), read by `tests/oracle/appearance/check_makeup.py` (`--layers` for the order checks).
