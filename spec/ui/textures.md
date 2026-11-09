# Textures for the interface: lookup by name, caches, sizes, filtering, missing textures, item icons

Ledger ids: ui.tex.*
Tier: exact (name resolution, sizes, which image a name gives, filters)
Oracle status: run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_B.py`) reproduced X1, X2, X4, X6, X7, X9, X11 to X13, X17 and part of X8 and X18; the rest is source only
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/textures.md`

This spec is what Lua sees of textures and what the interface draw calls do with them. The container of the pack files and the
rule "the pack loaded first wins" are in [texture-packs](../data/texture-packs.md) (C1 to C8, from observation); this spec adds
how a name becomes a texture (the part that is source only), the data it carries, filtering and the missing case. Everything marked
"source only" has a probe `B_texture_*` that reads it from Lua in the stock client; none has an oracle run yet.

## Behaviour

Lua gets a texture object by name with `getTexture(name)` (or `tryGetTexture`, `getTextureFromSaveDir`, or from an item, a script
item, a moveable, a fluid). The object stands for one rectangle of an image page (a "sub-texture" of a pack page) or for a whole
image file. It has a size (the trimmed image), the original frame size and the offset of the trimmed image inside the frame.
Draw methods take the texture object (drawing.md D10 to D21). A name that finds nothing gives `nil`; the interface Lua usually
guards against it. Textures are cached by name for the whole run.

## Inputs

The name string, the loaded texture packs and their order, the files of the install and of the active mods, the save folder.

## Outputs

A texture object (shared: the same object for the same image), or nil.

## Rules

### Lookup by name

X1. **`getTexture(name)`** returns a shared texture or nil, resolved in this order (first hit wins):
    1. If the name has been looked up before and failed, nil at once (the failure is remembered, X5).
    2. The cache of earlier successful lookups by the exact name string.
    3. Unless the name ends in `.txt` or contains `/mods/`: the **bare name** is the name with every backslash turned into a
       slash, a trailing `.png` removed (exactly the four characters, lower case only), and everything up to and including the
       last slash removed. The bare name is looked up (case-sensitively) in the sub-textures of the loaded packs (rule X3 for
       which pack). A hit is cached under the exact name given.
    4. The exact name looked up as a pack sub-texture name (this matters for names with a dot or slash inside a pack name, and
       for `.txt` and `/mods/` names).
    5. A texture file registered earlier under that name by the engine (internal list).
    6. If the name has **no dot at all**: nil (and the failure is remembered).
    7. Otherwise the name is a file: it is mapped through the file lookup of X4; if it does not exist there and does not exist as a
       plain relative path from the game's working folder: nil (remembered, with a warning in the log). If it exists the
       image file is loaded as a texture, cached under the exact name, and returned.
    Source: class E (source only); probes B_texture_lookup, B_texture_props.
X2. **`tryGetTexture(name)`** first does X1. If that gives nil: names containing `..` give nil (an error is logged); otherwise
    the name is prefixed with `media/textures/` (and `.png` is appended unless the name already ends in `.png`) and looked up
    in the cache and then as a file (X4). Used for item icons and other names that may live in `media/textures`. Differences from
    X1: no remembered failure, a hit is cached under the prefixed name. Source: class E (source only); probe B_texture_lookup.
X3. **Pack order.** The pack sub-textures are in one table keyed by the bare name. The interface packs (`UI`, `UI2`,
    `IconsMoveables`, `RadioIcons`, `ApComUI`, `Mechanics`, `WeatherFx`) are registered at start-up in this order; the tile packs
    (`Tiles2x`, `Overlays2x`, `JumboTrees2x`, `JumboTreesBigs2x`, `Tiles2x.floor`, `B42ChunkCaching2x`,
    `B42ChunkCaching2x.floor`, `Clock2x`) when a game is entered; mod packs after all of them. For a bare name in several packs
    the earliest-registered pack wins ([texture-packs](../data/texture-packs.md) C8, oracle `tex-g1`: 119 of 143 duplicated names
    decided, all first-wins). Because the table is rebuilt whenever packs change, and the caches of X1 are emptied at that
    moment (including remembered failures), a name that failed before the tile packs were loaded can succeed afterwards.
    Source: class E and oracle (see C8).
X4. **File lookup.** A relative name such as `media/ui/Foo.png` is looked up in the table of files the game and the active mods
    provide, keyed by the **lower-cased** relative path; the active mods overlay the game's files in mod order (later wins).
    So file names are matched **case-insensitively** and a mod can replace a loose file by providing the same path. A name not
    in the table is tried as a plain path relative to the working folder (case-sensitive on Linux). The table includes the
    game's `media` folder, each active mod's `media` folder, and the cache folders for absolute names. Source: class E (source
    only); probe B_texture_lookup (names with other case).
X5. **Remembered failures.** A failed lookup of X1 is remembered by exact name until the packs change; creating the file later does
    not help. `tryGetTexture` (X2) is not remembered. Source: class E (source only).
X6. **Pack names shadow loose files.** Because step X1.3 looks the bare name up in the packs before any file is read, a loose
    file `media/ui/Foo.png` is never used when any loaded pack holds a sub-texture called `Foo`; `getTexture("media/ui/Foo.png")`,
    `getTexture("Foo")` and `getTexture("Foo.png")` then return the same pack texture. In the stock install 247 of the 1,539
    `.png` files under `media/ui` have the bare name of a pack sub-texture (and 18 of 6,152 under `media/textures`) and are
    shadowed; the stock Lua does not depend on which is used. Source: class A (file lists and the pack table: counts from the
    install's folder listing and the texture-pack reference), class E (source only for the rule); probe B_texture_lookup (a
    shadowed name returns the pack size).
X7. **Identity.** Looking the same image up under different strings that reach the same pack sub-texture (X1.3) returns the same
    object (Lua `==` and `rawequal` are true). Two spellings of the same loose file (`media/ui/Admin_Icon.png` and `media/ui/admin_icon.png`, or `media/../media/ui/circle.png` and `media/ui/circle.png`) give **the same object**
    (measured). Source: class E (source only).
X8. **`getTextureFromSaveDir(filename, saveName)`**: nil if either argument contains `..`; otherwise the file
    `<save folder>/<saveName>/<filename>` (the platform separator) is requested as a shared texture (X1 with the full path as the name:
    the bare-name step uses the last path segment, then the file step reads the file) with smooth filtering requested while it
    loads. The result is cached by that path (a changed file is not re-read; `Texture.reload(path)` exists for the engine's own
    thumbnails). Source: class E (source only); probe B_texture_lookup (nil for `..`; a missing file gives nil).
X9. **Filtering.** The interface packs (`UI`, `UI2`, `IconsMoveables`, `RadioIcons`, `ApComUI`, `Mechanics`, `WeatherFx`) are loaded
    with the flag "magnify nearest": when a pack texture is drawn **larger** than its size the picture is blocky (nearest);
    when drawn **smaller** the filter is linear; no mipmaps. Loose image files and the font page images are loaded with no
    flags: linear when enlarged and linear when reduced. The tile packs use mipmaps (not for the interface). Drawn 1:1 at whole
    pixels a texture is sampled without blending (drawing D33). A 1 by 1 texture is always nearest. The option `screenFilter`
    (`nearest`/`linear`) applies to the world picture, not to the interface. `useTextureFiltering(bool)` sets a flag that no
    texture reads in this build: it has no effect. Source: class E (source only); probe B_scale_filter (a pack texture and a
    loose file drawn at 3 times and half size).
X10. **Compression.** The option `textureCompression` (default off in the stock options) lets the engine ask the graphics driver to
    compress newly loaded textures; interface pack pages are loaded with the flag "magnify nearest" only, so they are not
    compressed; loose files and font pages may be. Compression is lossy (picture differences small); not specified further.
    Source: class E (source only).

### What a texture carries

X11. **Size and offsets.** For a texture from a pack: `getWidth()`/`getHeight()` are the size of the trimmed image (the rectangle
    on the page), `getWidthOrig()`/`getHeightOrig()` the size of the untrimmed frame, `getOffsetX()`/`getOffsetY()` the
    margin trimmed off at the left and top: all from the pack file (texture-packs C4: x, y, w, h, offset x, offset y, frame w,
    frame h). If the frame size is 0, `getWidthOrig` equals `getWidth`. For a texture from a loose file, the size is the image
    size, the offsets are 0 and the original size equals the size; the size is available at once from the file header even
    while the pixels are still loading. `getXStart/getXEnd/getYStart/getYEnd` are the texture coordinates of the trimmed image
    on its page, as fractions of the page size padded up to a power of two (a 453 by 447 page is 512 by 512): start =
    x / padded width, end = (x + w) / padded width. `getWidthHW`/`getHeightHW` are the padded page size.
    Source: class A (pack numbers, texture-packs C4), class E (rest, source only); probes B_texture_props (sizes of a fixed list),
    B_texture_lookup.
X12. **Readiness.** A texture can exist before its pixels are uploaded (`isReady()` false). Draw calls with a texture that is not
    ready draw nothing and do not fail (drawing D10). Sizes of a pack texture are known at once; of a loose file by reading the
    file header on first use. The interface packs are read during start-up before the menu. Source: class E (source only).
X13. **Name.** `getName()` is, for a pack texture, the bare name without `.png` (so every spelling of one pack image gives the same name); for a loose file it is the **absolute
    path of the file in the install** (for example `<install>/media/ui/Admin_Icon.png`), not the string that was given. `getTexture("media/ui/Container_Counter.png")` has the name `Container_Counter`. Source: class E (source only); probe B_texture_props.
X14. **Mask, solid, alpha.** `isSolid()` is true when the image has no transparent pixel; `getUseAlphaChannel()` is its opposite
    unless Lua changed it with `setUseAlphaChannel(bool)`. Pixel hit tests use the per-pixel mask the engine builds for some textures
    (`isMaskSet(x, y)`, coordinates in frame space: the texture offsets are subtracted). Not needed for drawing. Source:
    class E (source only).
X15. **Saving.** `texture:saveToZomboidDirectory(filename)` writes the texture as a PNG (with the page row order corrected) to
    `<cache folder>/<filename>` (nothing if `filename` contains `..`, with an exception thrown to Lua), creating the folder;
    `saveToCurrentSavefileDirectory(filename)` writes into the current save folder. The image written is the whole texture
    with the dimensions `getWidth()` by `getHeight()` taken from the top-left of its page, which for a texture that is a
    sub-rectangle of a page is **not** the sub-rectangle (a quirk; unknown). Source: class E (source only).
X16. **Counting.** Textures are shared assets with a reference count (`getRefCount`); the cache of X1 keeps every texture ever
    returned for the whole run, so nothing in the interface is released. Not specified further.

### Missing and special textures

X17. **Missing.** A name that resolves to nothing gives nil (X1.1, X1.6, X1.7). There is no placeholder image returned to Lua. In
    the interface draw methods a nil texture means "no texture": rectangles draw as flat colour (drawing D6), the other
    methods draw nothing or an empty box (D10, D11). The engine has a 32 by 32 checkerboard "error texture" and a 32 by 32 white
    texture, `white`, registered under `white.png`, `media/white.png` and `media/ui/white.png` (the white square is the
    `getTexture("white.png")` result: a 32 by 32 opaque white image). The error texture is not returned by `getTexture`.
    Source: class E (source only); probe B_texture_lookup.
X18. **Item icons.** An item's icon texture is found as follows (this is the rule behind the inventory icons; the item scripts are
    in [item-scripts](../data/item-scripts.md)):
    * Item types "normal", alarm clock, animal, drainable, food, literature, map, moveable and weapon use the icon texture that
      was resolved when the item script was loaded (`Item_<Icon>` for the item's script field `Icon`; the name of the
      resolved texture is `getItemTextureName(fullType)`).
    * Clothing and clothing-alarm-clock items look up `Item_<icon without .png>` followed, when the item has palette choices, by
      `_<palette choice with the palette prefix removed>` where the palette choice is picked **at random** among the item's
      choices at that call (so two calls can return different textures); with no palettes the suffix is empty. The lookup uses
      `tryGetTexture` (X2).
    * Container, key, radio and weapon-part items look up `Item_<Icon>` as given with `tryGetTexture`.
    * An unknown full type gives nil. `getItemTex(fullType)` returns the texture; `getItemTextureName(fullType)` its name.
    * Text markup for images inside a chat or tooltip text object tries `Item_<name>` and then `media/ui/Container_<name>`
      (fonts-and-text F30).
    Source: class E (source only for the rule); probe B_item_icons (names and sizes for a list of types; clothing with a
    palette called repeatedly).
X19. **Texture creation from Lua.** There is no Lua-visible constructor for an arbitrary texture; images from files other than
    the install and the save folder reach Lua only through `getTexture` with a path under the install or an active mod, or
    `getTextureFromSaveDir`. Mods supply files through their `media` folder (X4). Colour-modified textures (copies built by the engine from several images, used for clothing colouring and icons) are made
    inside the engine; their operations are not specified here.
    Source: class E (source only).
X20. **Colour objects used with textures.** The colour classes Lua sees (`Color`, `ColorInfo`, `ImmutableColor`) hold channels as
    floats 0 to 1; the constructors taking whole numbers 0 to 255 divide by 255 and the float constructor with four values clamps each to 0..1; **from Lua every number is a float**, so `Color.new(255, 128, 0, 255)` gives (1, 1, 0, 1) (clamped), not (1, 0.5, 0, 1); `Color.new(r, g, b)` with three numbers does not clamp and has alpha 1; `ColorInfo:setRGB` and `set` do not clamp (measured, run s4-probes-20261108T044532Z-b38ed1); the draw methods take channels as numbers 0
    to 1 (drawing D8 for the byte conversion). Source: class E (source only); probe B_color_objects.

## Quirks

Q-shadow (a pack name shadows a loose file with the same bare name, X6), Q-usefiltering (`useTextureFiltering` is inert, X9), Q-remember
(failures remembered, X5). Registry rows to be added at merge.

## Ranges and edge cases

* `getTexture("")`: no dot -> nil. `getTexture(nil)`: a Lua error.
* A name with backslashes: the bare-name step normalises them; the file step maps the name as given.
* A texture of 0 by 0 size draws nothing.
* Names are cached by exact string, so `"Foo"` and `"Foo.png"` are two cache entries pointing at the same texture.

## Randomness

Only the palette choice of X18.

## Lua-visible API

`getTexture(name)`, `tryGetTexture(name)`, `getTextureFromSaveDir(filename, saveName)`, `useTextureFiltering(bool)`,
`getItemTex(fullType)`, `getItemTextureName(fullType)`, `getSteamAvatarFromSteamID`, `getSteamAvatarFromUsername`, `getVideo`; the class
`Texture` (instance methods: `getWidth`, `getHeight`, `getWidthOrig`, `getHeightOrig`, `getWidthHW`, `getHeightHW`, `getOffsetX`,
`getOffsetY`, `setOffsetX`, `setOffsetY`, `getRealWidth`, `getRealHeight`, `getXStart`, `getXEnd`, `getYStart`, `getYEnd`,
`getName`, `isReady`, `isEmpty`, `isFailure`, `isSolid`, `isValid`, `isDestroyed`, `getUseAlphaChannel`, `setUseAlphaChannel`, `isMaskSet`,
`getRefCount`, `getID`, `getUVScale`, `split`, `split2D`, `splitIcon`, `setRegion`, `makeTransp`, `setAlphaForeach`,
`saveToZomboidDirectory`, `saveToCurrentSavefileDirectory`, `reloadFromFile`, `render`); static `Texture.getSharedTexture(name)`,
`Texture.getTexture(name)`, `Texture.trygetTexture(name)`, `Texture.getWhite()` where Lua can reach them.

## Harness

`ui_textures` (none yet): the probes `B_texture_lookup.lua` (a list of names and the answers: nil or size, name, identity),
`B_texture_props.lua` (a fixed list of interface textures: width, height, original size, offsets, texture coordinates, solid),
`B_item_icons.lua`, `B_scale_filter.lua` (picture). The harness compares the engine's answers line by line.

## Examined / not examined

Examined: the shared texture lookup functions, the pack registration and filter flags, the file mapping function, the engine texture
data (size, region, offsets), the item texture lookup in the Lua global functions, the save thumbnail path. Not examined:
asynchronous loading order and its effect on the first frames (a texture can be not ready for a few frames), colour-modified texture
operations, the animated and video textures, the nine-patch asset for Lua (`NinePatchTexture`) beyond drawing D35, texture
compression details, the model texture caches, `getRealWidth`/`getRealHeight` (set only by engine paths not read), thumbnail saving
beyond X15.

## Oracle confirmation

Run `s1-probes-20261108T041734Z-fdcc77`, checker `tests/oracle/ui/check_B.py`.

Confirmed: X1 (`media/ui/Box_Top.png`, `Box_Top`, `Box_Top.png`, the backslash form and `some/dir/Box_Top.png` return one object named `Box_Top` of 1 by 5; the lower-case and upper-case spellings of the bare name give nil;
`white.png`, `media/white.png` and `media/ui/white.png` are one 32 by 32 opaque white texture named `white`; `black` and `black.png` one 32 by 32 texture; names with no dot, a missing file, the empty name and `../etc/passwd` give nil;
`media/textures/Foraging/eyeconOff_Shade.png` loads as a loose file); X2 (`tryGetTexture("Foraging/eyeconOff_Shade")` and with `.png` find the file under `media/textures`, `getTexture("Foraging/eyeconOff_Shade.png")` is nil, `../x` is nil);
X4 (the loose file is found with other letter case); X6 (`getTexture("media/ui/whitebar.png")` returns the pack sub-texture of 3 by 10 (frame 5 by 12), the loose file is 12 by 40; the same object as `getTexture("whitebar")`); X7 (see the
correction above); X8 (nil for `..`-arguments and a missing save; the positive path was not observed: no save exists in the menu run); X9 (a pack texture drawn 3 times larger is the nearest enlargement of its pixels, 1.000 pixel-equal over the opaque pixels;
a loose file drawn 3 times larger is smooth: mean difference 2.2 to a bilinear enlargement against 17.4 to a nearest one); X11 (14 textures: (end - start) times the page size equals the size, the page sizes are powers of two (1024, 512, 128, 64, 32, 256),
`getRealWidth` and `getRealHeight` are 0; `Item_Hammer` 26 by 32 of 32 by 32 with offset (6,0), `Item_Axe` 31 by 31 of 32 by 32 with offset (1,1), `Box_TopLeft` 4 by 4 of 5 by 5 offset (1,1)); X12 (the loose file has size 58 by 34 while `isReady()`
is false); X13 (corrected above); X17 (nil is returned for a missing texture; `white.png` as stated); X18 for the types Axe, Hammer, Apple, Pistol (`Item_Axe`, `Item_Hammer`, `Item_Apple`, `Item_HandGun3`), Tshirt (`Item_TshirtGeneric`), Jacket_Padded
(`Item_JacketPadded_White`) and an unknown type (nil).

Corrected by the run: X13 (name of a loose-file texture) and X7 (loose-file identity was "not known").

Not observed (source only): X3 (pack order: from [texture-packs](../data/texture-packs.md) C8 only); X5 (remembered failures: the probe did not create a file afterwards); X8 positive path; X10; X14 to X16 (mask, save, counting);
X18 for Bag_DuffelBag, Key1, Shirt_Denim and Hat_Cowboy (nil: the probe's type names are probably wrong; probe `B_texture_icons2.lua` takes the types from the script manager) and the random palette choice (20 calls of each type gave one name);
X19; X20 (the probe `B_color_objects.lua` raised a Lua error calling a missing getter; rewritten with guards); the reduction filter of X9 (the half-size draws do not separate linear from nearest).

## Rules added by the call census (round 3)

Source for all of them: class E (source only) unless marked; the census `spec/ui/call-census.md` shows that the shipped interface calls these names (counts per frame in `.local/ui/census-full.tsv`); probe `B_names_census.lua` reads each one.

X21. **Colour getters.** `Color:getRedFloat()`, `getGreenFloat()`, `getBlueFloat()`, `getAlphaFloat()` return the channel as stored, a float 0 to 1 (not clamped by the getter; the four-float constructor clamps, X20). `ImmutableColor:getRedFloat/getGreenFloat/getBlueFloat` and `ColorInfo:getR/getG/getB/getA` the same. `Color:interp(to, delta, dest)` writes into `dest` the channel-wise value `this + (to - this) * delta` (no clamping; `delta` outside 0..1 extrapolates) and returns nothing. In a menu frame the shipped Lua calls the getters about 16,000 times, `interp` about 11,000 (per-frame colour fades). Probe B_names_census.
X22. **Colour tables (Lua helpers of the shipped shared Lua, not engine functions).** `colorToTable(c)` returns a Lua table `{r = c:getRedFloat(), g = c:getGreenFloat(), b = c:getBlueFloat(), a = c:getAlphaFloat()}`; `safeColorToTable(c)` returns the same for a non-nil colour and `{r = 1, g = 1, b = 1, a = 1}` for nil; `namedColorToTable(name)` looks the colour up by name in the colour list (`Colors.GetColorByName`) and returns white (with a logged warning) when the name is unknown. Source: class A (shipped `media/lua/shared/env.lua`, read as the definition of a Lua-visible name, no body copied).
X23. **Texture getters on script objects.** `Item:getNormalTexture()` returns the icon texture resolved when the item script was loaded (the same texture `getItemTex` returns for normal-type items, X18; nil when the icon file is missing); `Item:getIconsForTexture()` the list (`ArrayList` of text) of icon names declared for the item (**nil when none are declared**: measured for `Base.Axe`); `CraftRecipe:getIconTexture()` and `CraftRecipeListNode:getIconTexture()` the recipe's icon texture (nil when the recipe has none; Lua can replace it with `overrideIconTexture`); `SurvivalGuideEntry:getCategoryImage()` the **name** `SurvivalGuide_<entry id>_category_image` (a text, not a texture: Lua passes it to `getTexture`); a map symbol definition's `getTexturePath()` the texture name of the symbol as written in the definition. Behaviour of the data behind the names is in [item-scripts](../data/item-scripts.md) and [craft-recipes](../data/craft-recipes.md); the draw of such a texture is drawing D12 to D18. Probe B_names_census.
X24. **Texture compression option availability.** `getCore():allowOptionTextureCompression()` is true unless the platform is macOS without OpenGL 3.3 (so true on Linux and Windows); `getOptionTextureCompression()` is that value and the option `textureCompression` (default false). Source: class E.
X25. **Video textures.** A video texture object has `RenderFrame()`, which advances to the next decoded video frame (skipping frames when playback is late) and uploads it into the texture with nearest filtering and repeat wrapping; called once per rendered frame by the shipped video panels (60 calls in the census trace). Decoding is the video library's: not specified. Source: class E (source only).

### Names found by the call census (textures and drawing)

| Name | Disposition |
|---|---|
| `ColorInfo:getR/getG/getB/getA`, `Color:getRedFloat/getGreenFloat/getBlueFloat/getAlphaFloat/interp`, `ImmutableColor:getRedFloat/getGreenFloat/getBlueFloat` | X21 |
| global `colorToTable`, `safeColorToTable` (and `namedColorToTable`) | X22 (Lua helpers) |
| `Item:getNormalTexture`, `Item:getIconsForTexture`, `CraftRecipe:getIconTexture`, `CraftRecipeListNode:getIconTexture`, `SurvivalGuideEntry:getCategoryImage`, `MapSymbolDefinition:getTexturePath` | X23 |
| `Core:allowOptionTextureCompression` | X24 |
| `VideoTexture:RenderFrame` | X25 |
| `XuiColor:getR/getG/getB/getA/isValueSet/getAutoApplyMode/getLuaTableKey`, `XuiTexture:isValueSet/getAutoApplyMode/getLuaTableKey` | sim API getter: skin colour and texture values of the XUI style objects, behaviour in the element-tree and skin specs (named elsewhere) |
| `ItemVisual:getTint/getBaseTexture/setBaseTexture/getTextureChoice/setTextureChoice/getDecal/setDecal/setTint/copyBlood/copyDirt/copyHoles/copyPatches`, `HumanVisual:getHairModel/getBeardModel/getHairColor/getSkinTextureIndex/hasBodyVisualFromItemType`, `HairStyle:getLevel`, `HairStyles:FindFemaleStyle/FindMaleStyle`, `ClothingItem:getTextureChoices/getBaseTextures/getAllowRandomTint/hasModel`, `VoiceStyle:getPrefix/getVoiceType`, `Clothing:getColor`, the 32 item creation hook functions of the class `ItemCodeOnCreate` | sim API getter: character and clothing appearance, not researched in this share (players and items areas; [clothing-outfits](../data/clothing-outfits.md) N-rules for the data) |
| `ClimateColorInfo:setExterior/setInterior`, `ClimateManager:setSeasonColorDawn/Day/Dusk`, `WeatherPeriod:getCloudColor*` (6), `VehiclePart:createSpotLightColor` | world simulation colours, not researched in this share |
| `WorldMapStyleV1:newTextureLayer`, `WorldMapTextureStyleLayerV1:addFill/addTexture/setBoundsInSquares/setMinZoom/setTile/setUseWorldBounds` | world map style builder (world map spec), not researched in this share |

## Oracle confirmation, second run

Run `s4-probes-20261108T044532Z-b38ed1`. X20 confirmed and corrected (see X20): `Color.new(0.5, 0.25, 1.5, 2.0)` gives blue 1 and alpha 1; `Color.new(-1, 0.5, 0.5, -1)` gives red 0 and alpha 0; `Color.new(0.5, 0.25, 1.5)` keeps blue 1.5 with alpha 1; `Color.new(255, 128, 0, 255)` gives (1, 1, 0, 1); `ColorInfo:setRGB(2, -1, 0.5)` stores 2, -1, 0.5. `B_texture_icons2` raised a Lua error (guarded now): X18 palette randomness still not observed.

## Oracle confirmation, series 5 (round 4)

Run `s5-probes-20261108T050658Z-7998f0` (B_names_census, first part): X21 confirmed (`Color` float getters give the stored 0.2, 0.4, 0.6, 0.8; `interp` toward (1,0,0,0) by 0.25 gives 0.4, 0.3, 0.45, 0.6; by 2.0 gives 1.8, -0.4, -0.6, -0.8, unclamped; `ImmutableColor` getters give 0.5, 0.25, 0.125); X22 confirmed (`colorToTable` gives the four channels; `safeColorToTable(nil)` and `namedColorToTable("NoSuchColorZz")` give r = g = b = a = 1). Still source only: X23, X24, X25, F30 (the probe stopped at the halo colours; fixed, rerun); the item-type icon probe `B_texture_icons2` found no rows (it used a method the item class lacks); fixed to use the item type enumeration.

## Oracle confirmation, series 6 (round 5)

Run `s6-probes-20261108T051831Z-a65a3e` (B_names_census, B_texture_icons2): X23 confirmed for `Item:getNormalTexture` (`Base.Axe` gives `Item_Axe`, 31 wide) and the correction above; X24 confirmed (`allowOptionTextureCompression()` true on Linux, `getOptionTextureCompression()` false by default); X18 (15 item types picked one per item type from the script manager: 14 resolve to a texture, for example `Base.PipeBomb` to `Item_PipeBomb` (31 wide), `Base.Hat_GasMask` to `Item_GasMask`, `Base.RosewoodMap` to `Item_Map`, `Base.Animal` to `Item_WoolRaw`, a moveable poster `Base.Mov_PosterOmega` to the 20-pixel texture `Question_On`; the key type `Base.Key1` gives nil); no stock item with several palette choices was found among the first 40 types, so the random palette choice stays source only. X25 stays source only (video decoding is not observable here).

## Final counts (after series 6)

Ledger rows of this spec (`.local/ui-work/ledger-B.tsv`): 21 rows, 12 verified by the oracle (`tests/oracle/ui/check_B.py`), 5 partly observed, 4 still source only. The rules that stay source only are those listed as "Not observed" in the Oracle confirmation sections above; the reason for each is a missing fixture (no world frame, one player, no save, no resize inside a run), a probe that has to be rerun, or a quantity that Lua cannot read or a picture cannot show.
