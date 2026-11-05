# Items on surfaces and on the floor: where they are drawn

Ledger ids: render.items.position.001, render.items.height.001, render.items.draw.001
Tier: free (the position numbers are exact where marked; the picture of an item is a 3D model and is not specified here)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

An item lying on the floor, a table, a counter, a bed or a shelf top is a floor-item object of its square with its own place
inside the square: fractions x, y of the square and a height. It is drawn after the furniture of its square, at the screen point that
the projection (`spec/render/projection.md` W1) gives for that place, as a small picture or a model lying on the surface. The stock draws
them in the interior scenes (paperwork, newspapers, markers, pills, pillows on beds, kitchen things); **our renderer draws no floor
items at all**, which is a visible gap in every interior with loot. This spec states the position and draw order that the measurements
allow, and says what is open. Provenance: `spec/PROVENANCE.md`, entry `spec/render/items-on-surfaces.md`.

## Inputs

For each floor item: the square, the fractions (`wx`, `wy`, each 0 to 1) and the height `wz` in levels (the sidecar's `visibility.squares[].objects`
entries `WorldInventoryItem#it=<full type>;wx=..;wy=..;wz=..`, scene key `objinfo`, runs `int-g2`, `int-g3`); the item's script (world model or icon);
the objects of its square (their `Surface`, `ItemHeight`, stack offsets of `objects.md` P2, alpha).

## Outputs

The screen point of the item and the pixels it covers; its alpha.

## Rules

I1. A floor item is an object of its square's object list and stands **after the square's other objects** (the listings show the items last in the list of every square that has any: 34 of 34 squares). Source: oracle.
I2. Its place is the world point (x + wx, y + wy, z + wz) (x, y, z the square's coordinates; wz in levels, 96 units a level, 192 screen
    pixels). Projected by W1 and the camera of the frame (C1), the centre of the item's picture is at that point to within the 2 pixels the
    eye can read: the paperwork on the desk at (10635, 9381) predicted at screen (770.7, 306.8) shows its sheet centred at about (771, 305); the
    newspaper at (10635, 9382) predicted (717.2, 333.5) shows at about (716.6, 331.6) (`r_int_items_office`, `int-g3`; read by eye from the 7x crop, not a pixel
    measurement). The picture lies flat on the surface in the isometric plane (a parallelogram), it is not an upright sprite. Source: oracle (picture),
    S4 of `projection.md` (the rule).
I3. Height values seen (wz times 96): 0 (floor), 13, 15, 24, 29, 34, 35. Of the 65 items of `int-g2` and `int-g3`, 48 have a height (rounded) that equals the
    rounded value Surface + height offset + ItemHeight of one object of their square (the values the client holds, `objects.md` P2); 6 are 1 to 2 units lower than that
    value (items on counters at 35 where the client holds 36, on a low table at 15 against 16: the tile definition's value, which the loot code uses, against the
    companion file's override); 3 are 1 unit higher (15.9 on 15); 4 are 8 units lower (13 on 21, 15 on 23, kitchen and shelf items) and 4 are at 0 on an object of surface 57 (a fridge
    top with items inside): cases not understood (question R-items-height). The engine must store the height with the item and not recompute it from the surface.
    Source: oracle (45 items in 7 buildings, 20 more in 3 item scenes). Class E read: when a square is made, placed items snap to one of the surface values of its objects;
    not reproduced by an oracle.
I4. Draw order: in the translucent pass of the chunk (`objects.md` T2), for each square after its translucent objects and before its south-east
    attached objects; so an item is covered by furniture of squares later in the order y then x (a tall piece south or east of it). Source: class E read;
    not measured (question R-items-order). The item takes the alpha of the surface object under it when its height is above 0.01 (so it fades with the table in a
    cut-away room); an item at 0 keeps alpha 1. Source: class E read; the listings show item alpha 1.000 always, including on tables of target alpha
    0.66, so the item's own alpha field is not the drawn one: not measured.
I5. Pictures: the stock draws an item as a 3D model when its script has a world model and as the flat inventory icon otherwise; the icon, when used, is drawn at
    scale `scaleWorldIcon` of the script with its centre on the point horizontally and three quarters of its height below the point (source only; question
    R-items-model). Models are in `spec/data/models.md` territory and are not specified here.
I6. Items of the loaded map: the stock's map files carry no items; the ones in the scenes come from the loot code at world start (random per world, the table of 10 items at (10693, 9400) listed in `ero-e0` has none in `int-g2` and `int-g3` of the same seed), so the item scenes are compared by position rule, not by contents. Source: oracle.

## Ranges and edge cases

- Items on the floor have height 0 and are drawn on the floor of the square; two items of one square can overlap.
- An item whose square is not drawn (cut-away walls, the square's level above the player) is not drawn.
- Items on a surface that was removed fall to the floor within seconds (`projection.md` S4 note); the oracle scene `r_order_items` shows that.

## Randomness

The place (fractions, heights) comes from the loot code and from the player; it is random per world and not specified here.

## Lua-visible API

Names only (class D): `IsoWorldInventoryObject:getItem()`, `getWorldPosX()`, `getWorldPosY()`, `getWorldPosZ()`, `getXoff()`, `getYoff()`, `getZoff()` (fractions and
height), `IsoGridSquare:getWorldObjects()`, `AddWorldInventoryItem(item, xoff, yoff, zoff)`.

## Harness

Scenes `r_int_items_b3`, `r_int_items_b5`, `r_int_items_office` (run `int-g3`, `--dwell`, objinfo) and the interiors of `objects.md`. Our renderer's version: the same scene
files; the comparison is the picture difference over the box of each item's predicted point (a 40 by 30 pixel box around the I2 point, luma blur 3 by 3, at most 4 percent
changed once items are drawn); today ours draws no item, so the box shows the surface only (measured: `r_int_items_office` RMSE 22.1 percent, SSIM 0.642, changed 40.9 percent
of the whole frame, which is dominated by the cut-away walls, not by the items).
