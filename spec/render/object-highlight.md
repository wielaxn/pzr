# Object highlight: the flags a script sets on an object and the tint the object is drawn with

Ledger ids: `render.objects.highlight.flags.001`, `render.objects.highlight.tint.001`, `render.objects.highlight.kinds.001`   Tier: exact for the flags, fitted for the tint's numbers
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/object-highlight.md".

Written by the implementer of task OBJ-HIGHLIGHT (Track C) from stock oracle runs only (the user-interface oracle, `tools/oracle/ui_oracle.py`, probes `tests/oracle/ui/probes/HL_hover.lua`, `HL_tint.lua`, `HL_tint2.lua`,
`HL_tint3.lua`, `HL_flags.lua`; runs `.local/ui/hl_hover-*`, `ht_tint-*` to `ht_tint7-*`, `ht_flags-*`, silenced, scratch profile). No decompiled source and no shipped Lua was read for OH1 to OH8. OH9 to OH14 (2026-11-17, spec writer) come from reading the game's own render code and the shipped shaders (class E and class A, source only, tagged);
what the shipped Lua calls and when is [object-highlight-callers](../ui/object-highlight-callers.md).

## Behaviour

An object of the world can be highlighted by a script. Nothing is highlighted by the pointer alone: a pointer resting on a door, a window, a container or a floor item, with the pick confirmed by a click at that
pixel, leaves the object's highlight flags false and the picture unchanged (measured: OH-M1). What the script sets is a flag per local player, a colour, and an outline; a highlighted object is drawn in the
highlight colour in place of the light of its square.

## Rules

- **OH1 Flags per player.** An object keeps for each of the four local players: highlighted or not, a highlight colour (red, green, blue, alpha), outlined or not, outline attached or not, and an outline colour. A setter without a player
  index sets all four, with an index that one. `isHighlighted()` (no index) answers true when any player holds it, `isHighlighted(i)` that player's. The same for `isOutlineHighlight`, `isOutlineHlAttached`. `getHighlightColor()` answers the
  first player's colour and `getHighlightColor(i)` the player's; the answer is a colour object that prints `Color (r,g,b,a)`. Measured: OH-M2 (`HL_flags.lua`, one door, every overload).
- **OH2 Render count of `setHighlighted`.** `setHighlighted(flag)` and `setHighlighted(index, flag)` set the flag for one render, as with the render count `true`; `setHighlighted(flag, once)` and `setHighlighted(index, flag, once)` hold it until
  turned off when `once` is false and for one render when true. Read each frame after the set, a flag set for one render answers true twice and false after. The default highlight colour is (0.9, 1.0, 0.0, 1.0) for every player and every object kind. Measured: OH-M2.
- **OH3 What a highlighted object is drawn with.** Each pixel of the object's sprites is `(1 - a) * S * light + a * T`, `S` the sprite's own colour, `light` the colour the square's light multiplies it by, `a` the highlight colour's alpha and `T` the tinted colour of OH4,
  cut to 0 to 1. `T` does not depend on the square's light: the same sprite on squares of light 0.94 and 0.81 shows the same pixel under a white tint (measured: OH-M3). Alpha 0 is the untinted picture; a white tint at alpha 1 shows the sprite at full
  strength; a black tint at alpha 1 is black. The tint is the same at zoom 1 and 0.5. All sprites of the object are tinted (its attached sprites too); a translucent sprite (a glass door, a window) is tinted in its own colour and blended over what lies behind it as
  without a tint (measured: OH-M3, `ht_door_*`, `ht_window_*`).
- **OH4 The tinted colour (fitted).** With `H` the highlight colour's red, green, blue and every number in 255ths of a byte, `T_c = S_c * (MIX_c . H) + (OFFSET_c + SHIFT_c . H) / 255` for the output channel `c`, with
  `MIX` = [[0.8854, 0.1097, 0.0050], [0.0152, 0.9767, 0.0081], [0.0116, 0.0802, 0.9081]], `SHIFT` = [[16.782, 1.374, 0.641], [1.624, 17.574, 0.153], [2.282, 4.947, 11.766]], `OFFSET` = [-18.797, -19.351, -18.995]. The constraints are that a white tint
  gives `T = S`. The mechanism is not known: the channels mix (about a tenth of the green goes into red and blue) and a tint darker than white takes about 19 of 255 away in proportion to its darkness (a half-grey tint gives half of the sprite minus about
  10). Fitted to 29 colours and alphas on the opaque pixels of four sprites (a white, a teal, a green and a grey appliance and a dark wood cabinet); held out on a second run at another place (different squares and lights):
  the stock's mean pixel over an object under the default colour 0.993 to 1.008, under the option colours 0.97 to 1.02, over dark sprites 0.93 to 1.07 (OH-M4).
- **OH5 The colours the game itself holds.** The client options `objHighlightColor` (default 0.98, 0.56, 0.11), `worldItemHighlightColor` (0.5, 1.0, 1.0), `goodHighlightColor` (0.0, 1.0, 0.0) and `badHighlightColor` (1.0, 0.0, 0.0) are read by the script
  and given to the object with `setHighlightColor`; the engine's flag does not read them.
- **OH6 Outline.** `setOutlineHighlight` with a player index turns the outline of that player on; `setOutlineHlAttached` likewise; `setOutlineHighlightCol(r, g, b, a)` (all players), `(index, r, g, b, a)`, `(colourObject)` and `(index, colourObject)` set the outline
  colour, which `getOutlineHighlightCol(index)` answers packed in one whole number: alpha in the top byte, then blue, green, red, each channel cut (not rounded) to a byte (0.2, 0.4, 0.6, 0.8 gives -862362061, red -16776961, a half alpha gives 0x7F);
  the default is -1. `getOutlineHighlightCol()` with no index does not exist. A drawn outline is a line about two pixels wide round the silhouette of every sprite of the object, in the outline colour, over the neighbouring sprites (picture seen
  in `ht_window_outline_*`; its width, colour, depth and the effect of "attached": OH15, measured). Open: the one-argument `setOutlineHighlight(flag)` set the flag in one run (`HL_tint.lua`) and not in another (`HL_flags.lua`) (`ui.object.highlight.002`).
- **OH7 What the pictures take.** Once a frame the world's pictures take the objects highlighted for the first player; objects the map holds by their square and their place in the square's list, floor items by item. A highlight set for one render counts
  one render for every player and is off after the second.
- **OH8 Kinds.** The same rules held for a door (including a glass door), a piece of furniture with containers, a piece of furniture without, a floor item drawn as a flat picture (a hammer, a plank; a box of nails is too small to measure) and a curtain
  (as a highlighted object of its own). A highlighted window tints its glass and curtain over a larger area than its frame alone (`ui.object.highlight.008`). An object on a square the player has not seen is not drawn tinted (the unseen square is black; measured on one
  container behind a wall in two runs).

- **OH9 [source only] The tint is a second picture of the object.** The world picture first draws every object plain; then, once per player picture, after the moving objects, the water and the animated
  attachments, the highlighted objects of that player are drawn again in the tint of OH3, over the plain picture (floors and walls go through their own shapers and take the same tint). The tint is made by
  colouring the sprite: the colour that multiplies each sprite pixel is `(1 - a) * (the square's light times the object's own colour) + a * H` per channel, `a` the highlight colour's alpha (times the blink alpha, OH13), `H`
  the highlight colour; the object's alpha stays the light's alpha. With `a` = 1 the sprite is multiplied by `H` alone, which is why the tint does not depend on the light (measured OH-M3). The attached and overlay
  sprites of the object take the same colour. Because the object is drawn twice, a partly transparent pixel (glass, a window's curtain edge) is blended twice and shows more coverage than a single draw (a candidate
  for `ui.object.highlight.008`); the mixing and offset of OH4 are not explained by the colour above and stay fitted (`.005`). An object whose target alpha is 0 (hidden by the cut-away, an unseen
  square) or that has no render layer is not drawn again, so it shows no tint (explains `.006` for a never-seen square; a remembered square is open). [S] gate H6.
- **OH10 [source only] One render, in pictures.** A flag set for one render is drawn once for each player the picture is made for, then dropped at the end of that frame; a script that sets it every frame has it
  drawn every frame. A held flag (`once` false) is drawn every frame until cleared. So the flag set for one render, read by the script after the set, answers true until the end of the frame in which it was
  drawn (consistent with OH2's "true twice"). The picture count of a single set is therefore one per player (`.007`). [S] gate H7.
- **OH11 [source only] Other objects.** A tree highlighted for a player is drawn with the highlight colour as its light colour (the full colour, not blended, light ignored). A corpse takes the highlight colour as its colour
  and its alpha as its opacity. A floor item drawn as a flat picture is blended as OH3; as a model (`.003`) it is drawn with the highlight colour in place of its light (the colour of the first player, opacity 1, light ignored), and it counts as highlighted when any player holds the flag, not the player the picture is for. [S] gate H5.
- **OH12 [source: game code, class E; shader files class A] The outline.** For each player's outline flag the picture takes: (1) the silhouette of the object, every pixel of its main sprite whose alpha is at
  least 0.5, plus its overlay and attached sprites when the attached flag of that player is on (animated attachments excluded); (2) a horizontal then a vertical thickening: each pass sums nine samples of the
  silhouette alpha spaced `radius` screen pixels apart (the pixel and four each side), times the outline colour's alpha, the outline colour's rgb; `radius` = 0.5 at zoom 0 falling linearly to 0.2 at zoom 2.5 (about 0.38 pixel at zoom 1, 0.44 at 0.5, 0.26 at 2: the halo reaches about 1.5, 1.8 and 1.0 pixels from the silhouette; the shader's nine taps and the sum are in the shipped shader files,
  the radius function is source only); (3) the result is drawn over the world with the silhouette itself cut out (an opaque silhouette pixel receives no outline: the object's own picture is not covered), after
  everything else of the world including the fog; outlines of objects whose square lies behind the character (object x + y less than the camera character's x + y) are drawn first and the character is cut out of
  them, so they never cover the character. Objects of different outline colours are thickened one colour at a time; where outlines overlap the later colour is blended over the earlier. The object's thickness setter is
  ignored in this mode. Consistent with the measured "about two pixels" (OH6). [S] gate H3 for the width at zoom 0.5, 1, 2 and the sum clamp.
  **[M 2026-11-17] The stock's pictures do not agree with the radius of this reading:** the outline is 3 whole pixels wide at zoom 0.25 to 1, 2 at 1.25 to 2.25 and about 1.4 at 2.5, not 1.5 pixels at zoom 1 (OH15); build to OH15's table, and take the radius reading as a lead for the mechanism only (the number of whole pixels steps with the zoom, which a smooth radius does not do).
- **OH13 [source only] Blink.** `setBlink(flag)` and `setOutlineHlBlink(flag)` (all players, or with a player index) multiply the tint's alpha and the outline colour's alpha by the global blink value. The blink
  value falls by 0.07 per 30th of a second (scaled by the time multiplier) from 1 to 0.15, then rises by the same to 1, repeating: a period of about 0.8 s. Used by the tutorial only.
- **OH14 [source only] The one-argument outline setters.** `setOutlineHighlight(flag)` sets the outline flag of all four players, and `setOutlineHlAttached(flag)`, `setOutlineHlBlink(flag)` likewise; the stock probe that
  saw the one-argument form not set the flag (`.002`) is not explained by this: re-run H2 before changing ours.

- **OH15 [M, stock pictures, 2026-11-17] The outline as the stock draws it: yes, there is one, and the tint is a separate thing.** Probes `HL_pane.lua`, `HL_outline_colours.lua`, `HL_outline_fog.lua` (queue OBJ-HIGHLIGHT-3), real pointer through the runner, loot window pinned open beside a container, 2 scenes (a kitchen counter, a fridge; runs `hl_pane-20261118T012154Z-aa8342`, `...T011557Z-45ec9b`, `hl_fog-20261118T013457Z-7df5aa`, `.local/ui/`), measured by `tools/parity/object_highlight_outline/measure.py` and `colours.py`. The container the loot window selects is drawn with **both** the held tint (OH3, object colour 0.98, 0.56, 0.11) **and** an outline; the container whose button the pointer rests on (another one selected) gets the outline **only**; with the container-outline option off the selected container keeps the tint and has no outline. The flags read at each case are those of callers OC1 and OC2 (`isHighlighted` true or false, colour (0.98, 0.56, 0.11, 1), outline and attached true, packed colour 0xFF1C8EF9 for the selected one; hover: highlighted false, outline and attached true, packed 0xFFFFFF7F; per player: player 1 false). The table:

  | Thing | Measured (stock) |
  |---|---|
  | Drawn colour, selected container (set 0.98, 0.56, 0.11, alpha 1) | (255, 152, 33), the same on every scene, every zoom, in fog |
  | Drawn colour, hovered button (set 0.5, 1, 1, alpha 1) | (148, 255, 255) |
  | Colour set against drawn | not the set colour: `drawn_c = clamp(sum_j M_cj * set_j + K_c)` in bytes, `set` the packed bytes (cut, not rounded), M = [[1.079, 0.1107, 0.0113], [0.0347, 1.1519, 0.014], [0.0318, 0.1116, 1.0575]], K = (-20.25, -20.41, -20.56); fitted to 19 colours (black, white, greys, the primaries and secondaries at full and half strength, five mixed colours), largest residual 0.42 of 255; fitted constants, `fitted:` |
  | Grey ramp as drawn | set 63, 127, 191, 255 draws 55, 132, 209, 255 |
  | Outline alpha 0.5 and 0.25 | the solid pixels keep the colour (255, 255, 255 for white); only the soft edge falls (1693 and 1237 changed pixels against 1727 at alpha 1): consistent with the sum of the nine taps times alpha cut to 1 |
  | Profile across a straight side, outside in, zoom 0.25 to 1 | one faint pixel (alpha 0.2), 3 solid pixels (alpha 0.97 to 1), then the object |
  | Same, zoom 1.25, 1.5, 1.75, 2, 2.25 | one faint pixel (0.2), 2 solid pixels |
  | Same, zoom 2.5 | one faint pixel (0.2), 1 solid pixel, one pixel of alpha 0.21 |
  | Effective width (sum of the alpha along a row), hover outline, counter run, zoom 0.25, 0.5, 0.75, 1 / 1.25, 1.5, 1.75, 2, 2.25 / 2.5 | 3.19, 3.12, 3.12, 3.12 / 2.15, 2.14, 2.14, 2.15, 2.12 / 1.35 |
  | Same, fridge run, zoom 0.25, 0.5, 1, 2 | 3.11, 3.09, 3.09, 2.09 (the window is 1280 by 720: the zoom is the game's reported zoom) |
  | Width over a slanted side | the same per row (the 2 to 1 sides give the horizontal run); a vertical run was not separated |
  | Selected-minus-tint-only width | 2.87 to 2.95 at zoom 0.5 to 1 (the first inner pixel is brighter than the plain outline: R 157 against 148 over the tinted edge) |
  | Placement | outside the silhouette; the object's own pixels (tint or plain) are not covered; the silhouette is the sprite's own shape and is not the faded shape of the cut-away: a fridge faded to a translucent picture by the cut-away has a crisp full outline |
  | A window | the outline runs round the frame and round each glass pane (a hole where the sprite's alpha is below 0.5), the curtain (an object of its own) is not in it |
  | Over fog | the full colour (255, 152, 33) in 1891 pixels where fog 1.0 changes the plain picture by more than 40 of 255: the outline is drawn over the fog layer (zoom 1; 102 such pixels at zoom 0.5) |
  | Over the black of a square the player has not seen | drawn: a container, door or window in a dark unseen room has its outline and no tint |
  | The character | the character stands behind the object (its x + y smaller than the object's): the outline is drawn over the character (a leg and a foot under the orange line); the character stands in front (x + y larger): the outline is cut by the body and does not cover it (two scenes) |
  | The attached flag | no visible change on a door and on a curtained window (the changed pixels are inside the character's idle-motion box): the effect on a window with a second sprite is not measured |
  | Noise | the same state twice differs in 0 to 150 pixels (the character's idle motion); the outline's pixels are 1000 to 3500 |

  The tint of the selected container against ours (same squares, same hour (12), ours the release build of 2026-11-17 17:29, `tools/parity/client_window/loot_highlight_window.py`; the two pictures aligned to the pixel): over the 7,000 to 14,000 pixels both show tinted, **ours is darker than the stock by 5 to 10 of 255 in each channel, in all four comparisons** (counter, character in front: stock mean (149, 86, 19), ours (141, 78, 10), minus 8.5, 8.3, 8.5; counter, nearer: minus 8.5, 8.2, 8.2; fridge in front: minus 9.8, 8.7, 8.4; fridge behind, drawn translucent by the cut-away: minus 6.0, 5.4, 6.3), a nearly equal amount in the three channels. The fit of OH4 is therefore low for the object colour by that constant on these sprites (4 to 5 percent of red, 8 to 10 of green, a third to a half of blue); the constant is part of no term of OH4 and is not explained (`.005`; H4 would say). Not measured: the gradient sprite (H4), an outline on a floor item, the outline of several objects with overlapping colours, a character's outline, zoom levels beyond 2.5 and below 0.25, a window larger than 1280 by 720, and an outline over a translucent object that is drawn later (an open window's glass).

## Measurements

- OH-M1 `HL_hover.lua`, `HL_tint.lua`: pointer rests on door, window, container (picks confirmed by clicking the grid of pixels round the object's point: the container's, the window's and the door's were picked, the floor item and a door frame were
  not): flags false, picture equal but for the player's idle motion.
- OH-M2 `HL_flags.lua` (`ht_flags-20261117T114137Z-5ee0e4`): the series of `isHighlighted(i)` over eight frames after each overload; colours by overload; outline flags and packed colours.
- OH-M3 `HL_tint.lua`, `HL_tint2.lua` (`ht_tint-20261117T110521Z-74bd90`, `ht_tint3-...`, `ht_tint6-20261117T112743Z-b88827`): colours (white, black, greys 1/8 to 7/8, the three primaries at four strengths, the secondaries, alphas 0 to 1) on objects made by `IsoObject.new`; pixels
  where the black tint is black are the opaque pixels. Per channel the output is linear in the sprite's colour (residual about one level).
- OH-M5 (OH15) `HL_pane.lua` (`hl_pane-20261118T012154Z-aa8342`, `hl_pane-20261118T011557Z-45ec9b`), `HL_outline_colours.lua` (same session as the first), `HL_outline_fog.lua` (`hl_fog-20261118T013457Z-7df5aa`): the outline's existence, colour, width at 10 zooms, depth against the character, the fog and the unseen black.
- OH-M4 `HL_tint3.lua` (`ht_tint7-20261117T113553Z-95c838`): the option colours and eight other colours on six objects at a second place; the pictures at zoom 0.5; floor items; a door and a window.

## Open questions

See `spec/QUESTIONS.md`, "OBJ-HIGHLIGHT callers": `ui.object.highlight.001` (answered by the Lua read, stock confirmation H1), `.002` (the outline's drawing is specified in OH12, its stock widths and the one-argument form need H2, H3),
`.003` (floor items as models: OH11, H5), `.004` (answered: [object-highlight-callers](../ui/object-highlight-callers.md)), `.005` (the mixing and offsets of OH4: H4), `.006` (a remembered square: H6), `.007` (OH10: H7),
`.008` (a window and its curtain: OH9, H8).
