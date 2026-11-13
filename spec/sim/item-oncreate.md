# Item creation hooks: what the item scripts' `OnCreate` functions do

Ledger ids: sim.inventory.oncreate.001 to .010 (refines sim.inventory.create.002, answers QUESTIONS `sim.inventory.oncreate.001`)    Tier: statistical (the draws), exact (the fixed effects)
Pinned build: 42.22 (steam build 26221929, `research-lock.json`)
Part of [inventory-engine](inventory-engine.md) CR6 and CR7; tables in [item-oncreate-tables.tsv](../data/item-oncreate-tables.tsv).

## Behaviour

An item script may name a function in its `OnCreate` entry. The 61 function names the build's 5,092 item scripts use are on 367 items (data: the install's `media/scripts`).
58 of the names start with `ItemCodeOnCreate.` and are **engine functions** (the engine exposes the class `ItemCodeOnCreate` to Lua as static functions; no shipped Lua defines
them): they give a new newspaper, magazine, book, photo, card, ring, gas mask, colourable object and the like its name, its mod data and its random content.
Three names start with `Fishing.` (`onCreateFish` on 20 fish, `onCreateFishingRod` on 2 rods, `onCreateChum` on the chum) and are shipped Lua
(`media/lua/shared/Fishing/fishing_properties.lua`) that runs unchanged on our Lua runtime; the engine owes the members they call (OC17).

Every draw below is independent of the others and of the world: the hook reads the new item (its script's tags, its subject lists, its display name, its fluid), the sandbox option
`StartYear` (only the date hooks, OC4), the translation table of the running language and the tables of this spec. It reads **no** world date or clock, no player, no square, no season
(measured: the dates come out the same at any clock; the probe has no player). Parity is by distribution (docs/clean-room.md): no draw order is specified.

## Inputs

- The new item: its full type, its script's `Tags`, `book_subject` and `magazine_subject` lists (data, lower-case ids without the `base:` prefix), its display name (the text of the script's `DisplayName`), its fluid container.
- Sandbox `StartYear` (1 to 100; the first year is the constant 1993, so the start year is 1993 + StartYear - 1; default 1, measured with 1 and 3).
- The translator: every name is the text of a translation key with arguments `%1 %2 %3` replaced, in the running language (the oracle runs English; keys are data in `media/lua/shared/Translate/EN/*.json`).
- The tables of [item-oncreate-tables.tsv](../data/item-oncreate-tables.tsv) (rows listed by table; a "list" table gives a row once per time the engine's list names it, or its stated weight).
- The forename and surname lists the shipped Lua registers at boot (`media/lua/shared/NPCs/MainCreationMethods.lua`: 993 male forenames, 1,320 female forenames, 3,799 surnames, duplicates count once per entry; texts of the keys `SurvivorName_*` and `SurvivorSurname_*`).

## Outputs

On the new item: its name; mod data keys (`collectibleKey`, `literatureTitle`, `printMedia`, `filterType`, `tankType`, `usedDelta`, `customName`, `staticModel`, `worldStaticModel`); the item's colour and custom-colour flag; used delta; learned recipes; "locked by" text; model index; tooltip.
Nothing else is written. The item is not moved, no event fires, no sound plays.

## Rules

Confirmation levels: **M** measured on the stock server (`tests/oracle/items/s1_item_oncreate.lua`; 231,400 items made per run, three plain runs and one with `StartYear=3`; the model check `check_oncreate.py` has 530 plain and 214 `StartYear=3` tests at 0 differences, the plain runs agree with each other at 0 differences);
**S** read from the engine's source only (the server has no textures and no placed objects, so these cannot be seen from the probe); **D** data of the install.

**OC1 When the hook runs (M for the order of effects on the item; S for the thread rule).** The function is called once, with the new item as its only argument, at the end of making an item from its script: after the item's fields,
visual and fluid defaults are set and before the item is given its random id, before an `...Empty` suffix empties the fluid container (so a fluid hook sees the script's fluid, not an empty container) and before the use fraction is applied.
It is called only when the item is made on the game's main thread (the dedicated server's main thread, the client's game thread, or the loader thread); an item made on another thread never gets the hook (S; this corrects the sentence "initialised later" of CR6).
The call is protected: an error in the function is logged and the item is still made. The item reads as initialised afterwards. A name that names no function does nothing. An item loaded from a save is first made from its script like any other item (so the function runs, on the loader thread) and the saved fields then replace what it wrote (S); nothing it writes survives a load, so our load may skip the call (a skip is a registered difference only if a side effect of a Lua hook is observable).

**OC2 Names (M).** A name is the translator's text of a key with arguments, never a fixed English string. The keys and their English forms (data):
`IGUI_Newspaper_Name` "%1: %2" (display name, title); `IGUI_ItemWithDisplayName` "%1: %2"; `IGUI_ItemWithDisplayNameNoQuote` "%1 (%2)"; `IGUI_MagazineName` "%1: %2 %3" (title, month name, year or issue);
`IGUI_MagazineNameNoIssue` "%1: %2"; `IGUI_ItemWithDisplayNameAndJob` "%1: %2 (%3)"; `IGUI_PhotoOf` "%1 of %2"; `IGUI_LocketText` "%1 with a Photo of %2"; `IGUI_SnowGlobeOf` "%1 of %2";
`IGUI_ScratchingTicketNameWinner` "%1 - Winner %2"; the month name is the text of `Sandbox_StartMonth_option<m>` (m 1 to 12). "Display name" is the script's display name before the hook renames the item (measured: `getDisplayName` of the made item returns the new name).
The new name is the item's name and its display name from then on; the custom-name flag stays off except for OC15 stock certificates.

**OC3 Draws (M).** "Uniform over a table" means every row has the same chance; a "list" table gives a row as many chances as it stands in the list, a weighted table gives each row its weight over the sum.
Rows added to the engine's tables by mods join the uniform draws (S). Every table row is reachable: the sampling saw all rows of the 13 long tables (columns "rows seen" in the table below).

**OC4 Dates of magazines (M, start years 1 and 3).** The functions of OC8 and OC10 make a date from a year `Y0 = 1993 + StartYear - 1` and a month:
- an item with the script tag `new` (data) gets year `Y0` and a month uniform over 1 to 7 (July is the outbreak month);
- any other item gets a year uniform over `minYear` to `Y0 - 1` (so `Y0` itself is never drawn; if the range is empty the year is `minYear`) and a month uniform over 1 to 12, except year 1993, whose month is uniform over 1 to 7
  (the 1993 test is the constant 1993, not `Y0`; it only matters when `StartYear` is 2 or more);
- `minYear` is 1970 for the subject magazines, 1953 for the TV magazine and 1953 for HottieZ (1973 for its HunkZ variant, OC10). It is **not** the magazine's own first year (quirk Q337: a magazine of the table with first year 1988 carried dates from 1970 in the sample).
Measured at `StartYear` 1: years 1970 to 1992 and months 1 to 12 (non-new), year 1993 and months 1 to 7 (new); at `StartYear` 3 new items are dated 1995 and the others 1970 to 1994, with year 1993 limited to January to July.

**OC5 Print media (M).** The newspapers (OC9), brochures and fliers write the mod data `printMedia`, a table with the four text fields `title` (key `Print_Media_<id>_title`), `info` (`Print_Media_<id>_info`), `text` (`Print_Text_<id>_info`) and `id` (the registry id in lower case:
`grandohiomall`, `kentuckyherald`, `nolansusedcars`; for a newspaper the id is the paper's, the keys carry the issue), and the mod data `literatureTitle` = the title key.
Their name is `IGUI_Newspaper_Name` (display name, title text) for brochures and fliers, and the title text alone for the four papers' issues.

**OC6 Tables (D for the install, S for the engine tables; M for coverage).** The engine's rows are in [item-oncreate-tables.tsv](../data/item-oncreate-tables.tsv): 1,187 books, 167 magazines, 224 comic books, 4 newspapers with their issues, and the other tables named in the function table. Every row the stock scripts can reach was seen in the draws
(books: 1,177 of 1,177 reachable, none outside the table; magazines 167 of 167; the 13 long uniform tables all rows, none outside). The table of weights is checked by chi-square at the sample sizes below, not row by row.

**OC7 Subject books, 122 items (M).** The name is `IGUI_MagazineNameNoIssue` (display name, text of the book's title key) and the mod data `literatureTitle` is the title key `IGUI_BookTitle_<id>`. The book is drawn uniformly from the books whose cover **matches** the item's cover and that have at least one of the item's `book_subject` ids.
The item's cover is hard when it has any of the tags `hardcover`, `hollowbook`, `fancybook` and soft when it has `softcover`; both or neither is "both". A book's cover matches when either side is "both" or both are equal. The item's list may repeat a subject (some do); a repeat does not change the chance.
Candidate counts of the 122 items run from 1 to 783. 122 of 122 items pass the share test at 200 samples each.

**OC8 Subject magazines, 50 items (M).** The magazine is drawn uniformly from the concatenation, over the item's `magazine_subject` list in order, of the magazines that carry that subject (a magazine with two of the item's subjects stands twice; no stock item lists two); an item with no subject draws from all 167 magazines (`Magazine`, `Magazine_New`).
The date is OC4 with `minYear` 1970. The name is `IGUI_MagazineName` (text of the magazine's title key `IGUI_MagazineTitle_<id>`, month name, year); `literatureTitle` is `IGUI_MagazineTitle_<id>_<month>_<year>` (month and year as plain numbers).
The year and month are independent of the title (quirk Q337).

**OC9 Newspapers (M).** `onCreateOldNewspaper` (`Newspaper`): the paper from the weighted old-newspaper table (33 entries, 22 papers: weight 3 for Knox Knews, The Kentucky Herald, The National Dispatch and Louisville Sun Times; 2 for Christian Bulletin, Muldraugh Messenger, Knox Frontline; 1 for the other 15), name = `IGUI_Newspaper_Name` (display name, text of `IGUI_NewspaperTitle_<id>`), mod data `collectibleKey` = the name; no `printMedia`.
`onCreateRecentNewspaper` (`Newspaper_Recent`, `Newspaper_New`): the paper uniform over the four (Kentucky Herald 5 issues, Knox Knews 6, Louisville Sun Times 5, National Dispatch 6; the table `newspaper`), then an issue uniform over its issues, or its **last** issue when the item has the tag `newspaper_new` (`Newspaper_New` does, `Newspaper_Recent` does not).
The four fixed-paper functions (`onCreateDispatchNewNewspaper`, `onCreateHeraldNewNewspaper`, `onCreateKnewsNewNewspaper`, `onCreateTimesNewNewspaper`) do the same with the paper fixed (none of the four items has `newspaper_new`: the issue is uniform over the paper's issues). Name = the text of `Print_Media_<issue>_title`; mod data per OC5. 1,000 to 3,000 draws per item pass.

**OC10 Other magazines (M).** `onCreateTVMagazine` (`TVMagazine`, `TVMagazine_New`): the date of OC4 (`minYear` 1953), type text `TVMagazine`, name `IGUI_MagazineName` (the item's display name, month name, year), `literatureTitle` `TVMagazine_<month>_<year>`.
`onCreateHottieZ` (`HottieZ`, `HottieZ_New`): with chance 1 in 20 it is the HunkZ variant: `minYear` 1973 (else 1953), the title text is the text of `IGUI_MagazineTitle_HunkZ`, type text `HunkZ`, the item's static model is `HottieZ2` and its world model `HottieZGround2` (written to the mod data keys `staticModel` and `worldStaticModel` and read back by the model getters), and its texture is `Item_MagazineNudie2` (S); otherwise the item's display name and type text `HottieZ`. `literatureTitle` is `<type>_<month>_<year>`. Measured HunkZ share 595 of 12,000 draws (0.0496) against 0.05.

**OC11 Comic books (M).** `onCreateComicBook` (`ComicBook`): a comic uniform over the 224 of the table `comic_book`; `onCreateComicBookRetail` (`ComicBook_Retail`): uniform over the comics marked in print (the engine redraws until one is). A comic with 0 issues: name `IGUI_MagazineNameNoIssue` (display name, title text `IGUI_ComicTitle_<id>`), `literatureTitle` = the title key.
A comic with n issues: an issue number uniform over 0 to n-1, `literatureTitle` = the title key + `#` + the number, name `IGUI_MagazineName` (display name, title text, `#` followed by the number written with as many digits as n has, zero padded).

**OC12 Photos, doodles, postcards, lockets, pets, catalogues, manuals (M).** All write a name and keys, nothing else (the world and static model of a photo come from OC18).

| Function | Items | Table (rows) and draw | Name | Mod data |
|---|---|---|---|---|
| onCreatePhoto | Photo | list `photo_list` (344 rows, each once) uniform | `IGUI_PhotoOf` (display name, text of `IGUI_Photo_<id>`) | `collectibleKey` = `IGUI_Photo_<id>`; `literatureTitle` = `OldPhoto_IGUI_Photo_<id>_<n>`, n uniform 0 to 999,999 |
| onCreateSecretPhoto | Photo_Secret | `secret_photo_list` (48) | same | `SecretPhoto_...` |
| onCreateRacyPhoto | Photo_Racy | `racy_photo_list` (12) | same | `RacyPhoto_...` |
| onCreateVeryOldPhoto | Photo_VeryOld | `very_old_photo_list` (138) | same | `VeryOldPhoto_...` |
| onCreateDoodle | Doodle | `doodle` (56) uniform | same | `Doodle_IGUI_Photo_<id>_<n>` |
| onCreateDoodleKids | DoodleKids | `doodle_kids` (47) | same | `Doodle_...` |
| onCreatePostcard | Postcard | `postcard` registry (300) uniform | same | `Postcard_IGUI_Photo_<id>_<n>` |
| onCreateSnowGlobe | SnowGlobe | `postcard_list` weighted (300 rows, weights 10, 20 or 30) | `IGUI_SnowGlobeOf` (display name, text) | `collectibleKey` = the name |
| onCreateLocket | Locket | `locket` (45) uniform | `IGUI_LocketText` | `collectibleKey` = item type + `_IGUI_Photo_<id>` (`Locket_IGUI_Photo_<id>`) |
| onCreateDogTagPet | DogTag_Pet | `pet_name_list` (228 rows; weights = times listed) | `IGUI_ItemWithDisplayName` (display name, text of `IGUI_PetName_<id>`) | `collectibleKey` = the name |
| onCreateCatalogue | Catalog | `catalogue` (56) uniform | `IGUI_MagazineNameNoIssue` (display name, text of `IGUI_<id>`) | `literatureTitle` = item type + `_IGUI_<id>` (`Catalog_IGUI_<id>`) |
| onCreateRpgManual | RPGmanual | `rpg_manual` (16) uniform | same (text of `IGUI_RPG_<id>`) | `literatureTitle` = `RPGmanual_IGUI_RPG_<id>` |
| onCreateBrochure | Brochure | `brochure` (22) uniform | OC5 | OC5 |
| onCreateFlier | Flier | `flier` (111) uniform | OC5 | OC5 |
| onCreateFlierNolan | Flier_Nolans | fixed id `NolansUsedCars` | OC5 | OC5 |

The random number `n` of a photo, doodle or postcard title is uniform over 0 to 999,999 (measured mean 500,000 within 2 standard errors in each of the six rows).

**OC13 Schematics, plans and clippings, 8 items (M).** `onCreateExplosivesSchematic` (`ExplosiveSchematic`, 15 recipes, 40 percent), `onCreateMeleeWeaponSchematic` (`MeleeWeaponSchematic`, 37, 30), `onCreateBlacksmithToolsSchematic` (`BSToolsSchematic`, 47, 50), `onCreateArmorSchematic` (`ArmorSchematic`, 53, 30),
`onCreateCookwareSchematic` (`CookwareSchematic`, 5, 40), `onCreateSurvivalSchematic` (`SurvivalSchematic`, 60, 40), `onCreateSewingPattern` (`SewingPattern`, 17, 0): the number of recipes is 1, or with the stated chance in percent `min(5, r)` where r is uniform over 2 to the list's size;
that many recipe ids are drawn, each uniform over the list's rows (a repeat is possible) and stored in the item's learned-recipe list. With exactly one learned recipe the name is `IGUI_MagazineNameNoIssue` (display name, the **translated name** of the recipe: the text of the recipe id's key in `Recipes.json`) and `collectibleKey` is that name; with several the name is the script's.
Measured shares of "more than one" at 2,000 draws each: 0.391, 0.2995, 0.5035, 0.298, 0.4105, 0.3835 and 0 (model 0.40, 0.30, 0.50, 0.30, 0.40, 0.40, 0), all within 1.6 standard errors; the list lengths 1 to 5 match the model.
`onCreateRecipeClipping` (`RecipeClipping`): one recipe uniform over the 20 rows of `food_recipe_list`; the learned-recipe list holds the recipe's **translated name** (not its id: quirk Q336); name `IGUI_MagazineNameNoIssue` (display name, translated name); `collectibleKey` = the name.

**OC14 Fixed-effect media (M).** `onCreateRecipeMagazine` (84 items): mod data `literatureTitle` = the item's full type, nothing else, no draw. `onCreateGenericMail` (`GenericMail`): the name is the text of the drawn letter's key `IGUI_<id>` from the weighted table `generic_mail_list` (21 letters of weight 10 and the plain `Letter` of weight 80);
`onCreateLetterHandwritten` (`LetterHandwritten`): the same from `letter_handwritten_list` (11 of weight 10, `Letter` 100). `onCreatePaperwork` (`Paperwork`): a number 1 to 6 uniform, world model `Paperwork<n>` (mod data `worldStaticModel`), texture `Item_Paperwork<n>` (S).
`onCreateStockCertificate` (`StockCertificate`): with chance 1 in 2 a company uniform over the 32 rows of `stock_certificate_2_list`, world model `StockCertificate2` (mod data `worldStaticModel`) and texture `Item_StockCertificate2` (S); otherwise a company uniform over the 31 rows of `stock_certificate_1_list`;
the name is `IGUI_ItemWithDisplayNameNoQuote` (display name, text of `IGUI_<company id>`), the custom-name flag is set and the mod data `customName` holds the name, `collectibleKey` is the display name ("Stock Certificate"). Measured second variant 3,033 of 6,000.
`scratchTicketWinner` (`ScratchTicket_Winner`): a prize from the weights `$1` 500, `$2` 300, `$5` 200, `$10` 100, `$20` 50, `$50` 25, `$100` 10, `$500` 5, `$1000` 2, `$5000` 1, `$10000` 1 (sum 1,194); name `IGUI_ScratchingTicketNameWinner` (display name, prize), texture `Item_ScratchTicket_Winner` (S), world model `ScratchTicket_Winner` (mod data `worldStaticModel`).
Measured at 6,000 draws: 2,499 / 1,489 / 1,021 / 515 / 258 / 137 / 45 / 22 / 10 / 3 / 1 (expected 2,513 / 1,508 / 1,005 / 503 / 251 / 126 / 50 / 25 / 10 / 5 / 5).

**OC15 People's names (M).** `onCreateIDCard` (10 items: `Badge`, `BrassNameplate`, `BusinessCard_Personal`, `CreditCard`, `CreditCard_Stolen`, `IDcard`, `IDcard_Stolen`, `Necklace_DogTag`, `Passport`, `PressID`), `onCreateIDCardMale` (`IDcard_Male`, `Necklace_DogTag_Male`), `onCreateIDCardFemale` (`IDcard_Female`, `Necklace_DogTag_Female`),
`onCreateMonogram` (the four signet rings): name `IGUI_ItemWithDisplayName` (display name, forename + a space + surname); the forename is drawn uniformly from the female list when the function is the female one, from the male list for the male one, and from the female list with chance 1 in 2 otherwise (else the male list); the surname uniformly from the surname list (lists in Inputs; a name in both lists is a draw like any other).
For the items that are readable literature (`BusinessCard_Personal`, `IDcard`, `IDcard_Female`, `IDcard_Male`, `IDcard_Stolen`, `Passport`, `PressID`) the "locked by" text is the decimal text of a number uniform over 0 to 999,999 (no zero padding: 6, 5 or 4 digits in 90, 9 and 0.9 percent). The forename class shares fit 0.5 within the standard errors in 3,000 draws per item.
`onCreateBusinessCard` (`BusinessCard`): name `IGUI_ItemWithDisplayNameAndJob` (display name, forename and surname with the 1 in 2 rule, text of `IGUI_<job id>` with the job uniform over the 115 rows of `job`);
`onCreateBusinessCardNolan` (`BusinessCard_Nolans`): the same with the job text `Nolan's Used Cars` (the text of the title key of the fixed flier).

**OC16 Colour hooks (M).** A colour is written to the item's colour (three channels, 0 to 1) and the custom-colour flag is set to true, unless noted.
`onCreateLipstick` (`Lipstick`): the weighted table `color_lipstick_list` (red 30, purple 30, green 10, blue 10, cyan 10, dark grey 10); `onCreateFabricRoll` (`FabricRoll_Cotton`, `Yarn`): **the same lipstick table** (quirk Q335); `onCreateSprayPaint` (`SprayPaint`): `color_spray_paint_list` (dark grey, white, red, blue, green, 10 each);
`onCreateToyPlane` (`ToyPlane`): `color_toy_plane_list` (dark grey, white, red, blue, green, light yellow, yellow green, 10 each); `onCreateRandomColor` (`ClosedUmbrellaTINTED`, `GuitarPick`, `Rubberducky`, `TestMug`, `Thread`, `ToyCar`, `UmbrellaTINTED`, `WaterDish`): uniform over the first 141 of the 142 named colours of table `colour` in its order — **the last (FruitPunch) is never drawn** (quirk Q334; measured 0 of 48,000, every other colour 286 to 388 times, expected 340).
The colour values are the table's channels (single precision). `onCreateSodaCan` (`SodaCan`): the item's custom colour is the colour of its primary fluid. `onCreateHairDyeBottle` (`HairDyeCommon`, `HairDyeUncommon`, `HairDyeRare`): the item's colour channels are set to the fluid container's colour when it has a primary fluid; **the custom-colour flag stays false**.
`onCreatePopBottle` (`PopBottle`, `PopBottleRare`): the fluid's colour is replaced for four fluids: Cola red (1, 0, 0), Ginger Ale blue (0, 0, 1), Lime Soda green (0, 1, 0), Pop yellow (1, 0.8, 0), every other fluid keeps its own colour; the custom-colour flag is true; the model index is 1 when the fluid is Pop and 0 otherwise. The fluid itself is the creation draw of the script's fluid list (CR4), not the hook.
Measured: the colour counts equal the counts derived from the fluid counts exactly (200 draws per item, the colour check in `check_oncreate.py`); lipstick 643 / 579 / 218 / 194 / 188 / 178 of 2,000 against 600 / 600 / 200 / 200 / 200 / 200.

**OC17 Gas masks and the Lua hooks (M).** `onCreateGasMask` (6 items): by the first tag the item has in this order: `gasmask` -> mod data `filterType` `GasmaskFilter` (`Hat_GasMask`, `Hat_NBCmask`); `respirator` -> `RespiratorFilters` (`Hat_BuildersRespirator`); `improvisedgasmask` -> `RagFilter` (`Hat_ImprovisedGasMask`);
`scba` -> mod data `tankType` `Oxygen_Tank` instead of `filterType` (`SCBA`, `HazmatSuit`). The used delta is a number k / 1000 with k uniform over 0 to 999 (single precision), written to the mod data `usedDelta` and set as the item's used delta (it never reaches 1.0). Measured over 1,000 draws per item: the tenths of 0 to 1 are uniform and the 2,000 draws of `Hat_GasMask` ranged 0.000 to 0.999 with mean 0.495.
The shipped Lua hooks need members the interface lists do not have yet: `onCreateFish` reads and sets the food's calories, lipids, carbohydrates and proteins (each multiplied by one factor), sets the item's world scale, base hunger, hunger change, tooltip and name, `setActualWeight` with the custom-weight flag on (items-containers W9), and calls the engine's slicing test (`RecipeCodeOnTest.cutFish(item, character)`: true when the food's actual weight is more than 0.6, else false; the item has the tooltip `Tooltip_Fishing_TooSmallForSlicing` when false; M at stored weights 0.5, 0.6, 0.61, 0.7).
`onCreateFishingRod`: mod data `fishing_LineType` uniform over the 3 line keys (`Base.FishingLine`, `Base.PremiumFishingLine`, `Base.Twine`) and `fishing_HookType` uniform over the 5 hook keys (`Base.FishingHook`, `Base.FishingHook_Bone`, `Base.FishingHook_Forged`, `Base.Nails`, `Base.Paperclip`) of the Lua tables (M, 400 draws of the two rods). `onCreateChum`: name = the text of `UI_Chum_Blank` ("Chum Base").
The 20 fish are measured by their name size word (Small, Medium, Big), the tooltip, actual weight, base hunger, hunger change and the four nutrition values (shares, means and standard deviations in the `hook.draw` rows; `check_oncreate.py` compares them with the same rule as every row; the stored weight is capped at 45 and four species reach the cap: Alligator Gar, Blue Catfish, Flathead Catfish, Paddlefish).

**OC18 Mannequin items (S).** `onCreateScarecrow` (`Mov_Scarecrow`) and `onCreateSkeletonDisplay` (`Mov_SkeletonDisplay`) make a mannequin at an unplaced position with the mannequin script `MannequinScarecrow02` and `MannequinSkeleton01` and store its saved state in the moveable item (an opaque blob the server probe cannot read); when the mannequin has a container its contents' weight is added to the item's weight (never, for a fresh one). Measured: name `Scarecrow` and `Mannequin`, weight 15 on both; nothing else is visible from Lua.
The blob matters when the moveable is placed (the mannequin appears with that script): the placing code is out of this spec (open: QUESTIONS `sim.items.mannequin.moveable.001`).

**OC19 Model index at creation (M, not part of the hooks, found while measuring).** An item whose script lists `StaticModelsByIndex` or `WorldStaticModelsByIndex` gets a model index uniform over the longer list's length at creation (before the hook): `Photo` 3 values (about a third each), `Photo_VeryOld`, `Badge`, `DogTag_Pet`, `LetterHandwritten` 2 values (half each); a weapon with `WeaponSpritesByIndex` draws over that list. The item's icon is the entry of `IconsForTexture` at the index when it has one.
A hook that sets the index (OC16 pop bottle) overwrites it.

## Per-function table (all 61 names; items; effect; confirmation)

| Function | Items | Effect | Level |
|---|---|---|---|
| onCreateSubjectBook | 122 | OC7 | M |
| onCreateRecipeMagazine | 84 | OC14 | M |
| onCreateSubjectMagazine | 50 | OC8, OC4 | M |
| Fishing.onCreateFish | 20 | OC17 (Lua) | M (results) |
| onCreateIDCard | 10 | OC15 | M |
| onCreateRandomColor | 8 | OC16 | M |
| onCreateGasMask | 6 | OC17 | M |
| onCreateMonogram | 4 | OC15 | M |
| onCreateHairDyeBottle | 3 | OC16 | M |
| onCreateFishingRod | 2 | OC17 (Lua) | M |
| onCreateFabricRoll | 2 | OC16 | M |
| onCreateHottieZ | 2 | OC10 | M (texture S) |
| onCreateIDCardFemale, onCreateIDCardMale | 2 + 2 | OC15 | M |
| onCreatePopBottle | 2 | OC16 | M |
| onCreateRecentNewspaper | 2 | OC9 | M |
| onCreateTVMagazine | 2 | OC10 | M |
| onCreateChum | 1 | OC17 (Lua) | M |
| onCreateArmorSchematic, onCreateBlacksmithToolsSchematic, onCreateCookwareSchematic, onCreateExplosivesSchematic, onCreateMeleeWeaponSchematic, onCreateSurvivalSchematic, onCreateSewingPattern | 1 each | OC13 | M |
| onCreateRecipeClipping | 1 | OC13 | M |
| onCreateBrochure, onCreateFlier, onCreateFlierNolan | 1 each | OC5, OC12 | M |
| onCreateBusinessCard, onCreateBusinessCardNolan | 1 each | OC15 | M |
| onCreateCatalogue, onCreateRpgManual | 1 each | OC12 | M |
| onCreateComicBook, onCreateComicBookRetail | 1 each | OC11 | M |
| onCreateDispatchNewNewspaper, onCreateHeraldNewNewspaper, onCreateKnewsNewNewspaper, onCreateTimesNewNewspaper, onCreateOldNewspaper | 1 each | OC9 | M |
| onCreateDogTagPet, onCreateDoodle, onCreateDoodleKids, onCreateLocket, onCreatePhoto, onCreatePostcard, onCreateRacyPhoto, onCreateSecretPhoto, onCreateSnowGlobe, onCreateVeryOldPhoto | 1 each | OC12 | M |
| onCreateGenericMail, onCreateLetterHandwritten, onCreatePaperwork, onCreateStockCertificate, scratchTicketWinner | 1 each | OC14 | M (textures S) |
| onCreateLipstick, onCreateSprayPaint, onCreateToyPlane, onCreateSodaCan | 1 each | OC16 | M |
| onCreateScarecrow, onCreateSkeletonDisplay | 1 each | OC18 | S (name and weight M) |

Total 367 items: 344 on the 58 engine functions and 23 on the 3 Lua ones.

## Differences we choose

The four functions implemented from samples (D259: old newspaper, subject magazine, gas mask, ID card with equal-chance draws) are replaced by these rules; D259 is retired by the task S1.1b. Quirks to keep (registry [fixes](../../docs/parity/fixes.md)): Q334 (the last named colour is never drawn), Q335 (fabric rolls and yarn use the lipstick colours), Q336 (a recipe clipping teaches the recipe's translated name), Q337 (magazine dates ignore the magazine's first year).

## Ranges and edge cases

- A table with one row gives that row (a subject book whose subjects match one book). An empty candidate list for a book is an error in the engine (a draw from an empty list); the stock items have none.
- `Rand.Next` of a non-positive bound returns 0 (the date's year range of OC4).
- The number draws of OC12 and OC15 are decimal text without zero padding.
- Language: the draws are language independent; the text is the language's. Our implementation must draw over rows and then translate, never draw over translated texts (two rows can share a text: `Letter`).
- Save and load: nothing is re-drawn on load (OC1). Items made through `AddItem(text)`, `AddItems`, loot spawning and recipes all go through the same creation and so through the hook (S; measured for `instanceItem` only).

## Randomness

All draws are listed in the rules with their tables; the measured shares are in OC9 to OC17 and in the `hook.draw` rows of the golden runs (`.local/golden/sim/s1_oncreate`, three plain runs 20261112T095358Z-b46ec3, 20261112T095548Z-01cccd, 20261112T095750Z-5fb0f7, and `s1_oncreate_year3` 20261112T095453Z-e6a2cb).
Test: a cell is within 4.5 standard errors and the chi-square p value of a field is at least 1e-5 (`check_oncreate.py`); at 3,000 draws a 10 percent share has a standard error of 0.55 percentage points.

## Lua-visible API

The engine owes the static functions of the class `ItemCodeOnCreate` named in the table above (58 names; the script names them as `ItemCodeOnCreate.<name>`) and the call `RecipeCodeOnTest.cutFish(item, character)`; the Lua hooks need
`InventoryItem` members `getCalories`, `setCalories`, `getLipids`, `setLipids`, `getCarbohydrates`, `setCarbohydrates`, `getProteins`, `setProteins`, `setWorldScale`, `getBaseHunger`, `setBaseHunger`, `setHungChange`, `setActualWeight`, `getActualWeight`, `setCustomWeight`, `setTooltip`, `setName` and `getModData`,
and the item getters and setters the table rows read in the probe: `getName`, `getDisplayName`, `isCustomName`, `getTexture`, `getColorRed`, `getColorGreen`, `getColorBlue`, `isCustomColor`, `getUsedDelta`, `getLearnedRecipes`, `getLockedBy`, `getModelIndex`, `getWorldStaticModel`, `getStaticModel`, `getTooltip`, `getNumberOfPages`.
Signatures are in [inventory-engine-surface.tsv](inventory-engine-surface.tsv).

## Harness

`tests/oracle/items/s1_item_oncreate.lua` (the probe: every hook item made 200 to 3,000 times, one `hook.draw` row per item) with the stock runner `tools/oracle/sim.py` (ids `s1_oncreate`, and `s1_oncreate_year3` with `--sandbox StartYear=3`);
`tests/oracle/items/check_oncreate.py` (golden against the spec's model, run against run, golden against ours with `--ours FILE`) and `check_s1.py --probe s1_oncreate`. Task S1.1b of [agent-queue](../../docs/plans/agent-queue.md).
