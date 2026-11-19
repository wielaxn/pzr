# Object highlight: who sets it, on what, for whom, in which colour and for how long

Ledger ids: `render.objects.highlight.pane.001`, `.floorrows.001`, `.worlditem.001`, `.key.001`, `.menu.001`, `.action.001`, `.cursor.001`, `.java.001`, `.outline.001`, `.once.001`   Tier: exact (flags and colours), statistical (pictures)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/object-highlight-callers.md".

Companion of [object-highlight](../render/object-highlight.md), which holds what a flag does to a picture (the tint, the outline, the render count). This file holds what sets the flags: the answer to question
`ui.object.highlight.004`. Written by a spec writer who read the shipped Lua as text and the game's own render and setter code (class E); no number here was taken from a stock run unless it says so.

## How each rule was established

Every rule carries a tag.

- **[L]** read in the shipped Lua text (class A). The call, its arguments and the order are exact for this build; the picture it gives is the other spec's.
- **[J]** read in the game's own code (class E), source only. Needs a stock run before it is trusted (the probe is named in the last section).
- **[M]** measured in a stock run (the earlier probes `HL_hover.lua`, `HL_tint*.lua`, `HL_flags.lua`).
- **[S]** a stock run is needed; the rule is the best reading and the gate says what to observe.

The shipped Lua runs unmodified on our Lua runtime, so every [L] rule is built by providing the setters and getters of the companion spec and the client options below; none of it is Rust logic. What the engine must
add itself is marked **engine**: calls the game makes from its own code and not from Lua (OC20 to OC25), and the drawing.

## The colours

The four client options (read by the Lua as `getCore():getObjectHighlitedColor()`, `getWorldItemHighlightColor()`, `getGoodHighlitedColor()`, `getBadHighlitedColor()`, each a colour object with alpha 1):

| Name | Default | Option key | Source |
|---|---|---|---|
| object colour | (0.98, 0.56, 0.11) orange | `objHighlightColor` | client options file default, [M] OH5 |
| floor-item colour | (0.5, 1.0, 1.0) pale cyan | `worldItemHighlightColor` | [M] OH5 |
| good colour | (0.0, 1.0, 0.0) | `goodHighlightColor` | [M] OH5 |
| bad colour | (1.0, 0.0, 0.0) | `badHighlightColor` | [M] OH5 |
| engine default of an object that was never given a colour | (0.9, 1.0, 0.0, 1.0) | none | [M] OH2 |

The option "outline containers" (`getOptionDoContainerOutline`, key `doContainerOutline`) defaults to true [J: option table; Lua reads it in OC1, OC2, OC15] and gates only the outline calls named below; the tint of a
selected container is not gated by it.

## A plain pointer hover sets nothing

- **OC0 [M, J, L]** No shipped Lua and no game code sets a highlight, tint or outline from the pointer resting on a world object. Measured on a door, a window and a container (companion spec OH-M1). The game has a
  stored "outline on mouse over" flag on doors, curtains, bins, bodies and floor items; it is saved with the object and read by nothing that draws (source only). Do not build a hover highlight. The owner's wish
  "objects that can be opened show a highlight under the pointer" is met by OC1 and OC2 (the windows of the player), which is what the stock does.

## The inventory and loot windows (one pair per local player)

Each local player has two inventory windows: the character's own inventory window and the loot window. Each has a selected container (the highlighted one of its container buttons), a collapsed state, and its player
index. The rules below run for each window with that window's player index and selected container, so a highlight is set **for that player only** (the flags are per player).

The "object of a container" is: the world object the container belongs to (a piece of furniture, a corpse, a bin); for a container inside an item lying on the floor (a bag on the floor) the floor item; for the floor
container and the character's own inventory no object (nothing is highlighted).

- **OC1 [L] Selected container: tint plus outline.** Every tick of the window (while it exists), if the window is not collapsed and the object of its selected container is not a living character (a corpse is
  allowed): that object gets `setHighlighted(player, true, false)` (held), then, if the outline option is on, `setOutlineHighlight(player, true)`, `setOutlineHlAttached(player, true)` and
  `setOutlineHighlightCol(player, r, g, b, 1)` with the object colour, then `setHighlightColor(player, object colour)`. Net state per tick: highlighted (held), colour = object colour with alpha 1, outline on and
  attached with the object colour, alpha 1. This also answers `ui.object.highlight.001`: the pane puts the object colour on the container it selects, which is why the stock draws it in (0.98, 0.56, 0.11) while
  an object given no colour answers the engine default; no engine rule is hidden here. [S] gate: with the loot window open on a container, `getHighlightColor(0)` of that container answers (0.98, 0.56, 0.11, 1). **[M 2026-11-17, stock probe `HL_pane.lua`, H1 for the container] confirmed in 2 scenes and 3 runs, selection made with the real pointer: after the click on the container's button `isHighlighted(0)` true, `getHighlightColor(0)` (0.98, 0.56, 0.11, 1), `isOutlineHighlight(0)` and `isOutlineHlAttached(0)` true, `getOutlineHighlightCol(0)` -14905607 (0xFF1C8EF9), `isHighlighted(1)` false; before any selection the colour is the engine default (0.9, 1, 0, 1) and every flag false; with the container-outline option off and the container selected again the tint stays true, outline and attached are false (the packed colour of the earlier selection stays); selecting the floor button or another container clears all three. The picture has the tint and the outline (OH15). Hiding the loot window with `setVisible(false)` while a container is selected did NOT clear the container's tint and outline in the stock (seen on a sink, 2 pictures); the close button and the collapse were not tried.**
- **OC2 [L] Hovered container button: outline only.** When the pointer enters a container button of an expanded window, and the outline option is on, and the button's object is not the window's selected container, not
  already outlined by this window, not highlighted by another piece of code (OC4), and not a living character: that object gets `setOutlineHighlight(player, true)`, `setOutlineHlAttached(player, true)`,
  `setOutlineHighlightCol(player, floor-item colour, alpha 1)`. No tint flag is set. When the pointer leaves the button (and the object is not the selected one, and the button is the same container type) the three calls are
  undone: `setHighlighted(player, false, false)`, `setOutlineHighlight(player, false)`, `setOutlineHlAttached(player, false)`. Selecting any container button, a refresh of the buttons that removes the hovered one,
  and the window collapsing also undo it. **[M 2026-11-17] confirmed for the container's own button: pointer on the button with the floor selected: `isHighlighted(0)` false, outline and attached true, packed colour -129 (0xFFFFFF7F, the floor-item colour 0.5, 1, 1 cut to bytes), `isHighlighted(1)` false; pointer away: outline and attached false (the packed colour stays). The picture: the outline only, drawn in (148, 255, 255) (OH15).**
- **OC3 [L] Clearing the selected container.** When the selected container changes, or the window collapses, the previously selected object gets `setHighlighted(player, false)` (one render count false),
  `setOutlineHighlight(player, false)`, `setOutlineHlAttached(player, false)`. Closing the window or hiding it clears the floor-item rows (OC5) of its pane.
- **OC4 [L] Priority of another highlighter.** The windows keep a per-player set of objects "highlighted elsewhere". The world menu options (OC10 to OC12) and the moveable scrap action (OC15) add the object to
  the set when they turn a highlight on and remove it when they turn it off, then tell both windows of that player to re-run OC1. While an object is in the set the windows neither set nor clear its flags.
- **OC5 [L] Floor-item rows: tint plus outline of the item on the floor.** Every render of an inventory list (the character's list and the loot list), the list first clears every floor item it highlighted last
  render (`setHighlighted(player, false)`), then, for the rows the pointer is on, the selected rows and (with a controller) the controller's row, for every inventory item of those rows that lies on the floor (it has a
  world object on a loaded chunk): `setHighlighted(player, true, false)` on the floor item, once per item (a stack row highlights its items until one that is not an item). Net: while the pointer rests on a row of an
  item that lies on the floor, that floor item is highlighted for that player; leaving the row clears it at the next render. The floor item's own setter gives the colour and the outline (OC6), so no colour call
  is made by the list.
- **OC6 [J] Floor items force their own colour.** For a floor item, `setHighlighted(player, flag)` and `setHighlighted(player, flag, once)` (not the forms without a player index) also set that player's highlight
  colour to the floor-item colour with alpha 1, set that player's outline flag to the same `flag`, and set that player's outline colour to the floor-item colour. A colour the script sets earlier or later wins
  by order, as with any setter. A floor item highlighted through the world menu (OC10) therefore carries the floor-item colour twice. [S] gate: `getHighlightColor(0)` and `isOutlineHighlight(0)` of a floor item right
  after `setHighlighted(0, true, false)` answer (0.5, 1, 1, 1) and true.
- **OC7 [L, J] Doors a key opens.** While the pointer rests on a key row of the **character's own** inventory list and its tooltip is showing, the list calls `Key.setHighlightDoors(player, key item)` every tick;
  when the tooltip is not showing or the row is no key, or the list is not visible, it calls it with `nil`. The call:
  with a key item that is neither a padlock nor a digital padlock, for every door (a door, or a thumpable that is a door) on the player's floor in the 40 by 40 squares around the player (20 each way), in
  both orientations of a square: sets that player's highlight colour to the object colour (all doors in the area, whatever the key), and sets `setHighlighted(player, true, false)` for the doors that open with the
  key, provided the door's square or the square on its other side has been seen by that player; before that it clears the flag of the doors it highlighted last call (`setHighlighted(player, false)`). With `nil` or a padlock, it clears the flag of the
  doors it highlighted (`setHighlighted(player, false, false)`) and forgets the key. No outline. A key that opens nothing highlights nothing. Engine: `Key.setHighlightDoors(int, InventoryItem)` is
  a no-op in our class table today (the engine must provide the loop; it is the game's, not the Lua's). [S] gate: a key to a door within 20 squares gives that door `isHighlighted(0)` true and
  colour (0.98, 0.56, 0.11, 1) while the tooltip shows, false one tick after it hides; a door of another key stays false.

## The world menu (right-click menu)

- **OC8 [L] Option hover calls.** A menu option may carry a highlight function and its arguments. Each render of the menu (the menu is visible and its option under the pointer is known) the menu compares the option
  under the pointer with the last one: when it changes, the old option's function is called with `false` and the new one's with `true`. When the menu hides, or (for the first player's menu only) the pointer leaves it, the
  last option's function is called with `false`. A submenu's options work the same in the submenu. Moving to another option calls off then on in that order, in one render. [S] gate: with the menu open and the
  pointer moved from option A to option B, the flags of A's object are false and B's true after the move; Escape clears B.
- **OC9 [L] Which options carry one.** Only these shipped options carry a highlight function: the grab-corpse option of the world menu (and the corpse options of the animal menus), the animal body options
  (grab, butcher, hook), the disassemble menu's options (OC11), two animal options (OC12), and the debug menu's character options (OC13). The two world-menu functions for highlighting a grabbed item or
  several (`handleGrabWorldItem_onHighlight`, `..._onHighlightMultiple`) are defined and given to no option: the Grab list does **not** highlight floor items when the pointer is on its entries. [L] (checked by
  searching every shipped Lua file for the assignment).
- **OC10 [L] A body or item option: tint plus outline in the floor-item colour.** On `true`: `setHighlighted(player, true, false)`, `setHighlightColor(player, floor-item colour)`, `setOutlineHighlight(player, true)`,
  `setOutlineHighlightCol(player, floor-item colour)`; the attached flag is not touched. On `false`: `setHighlighted(player, false, false)` and `setOutlineHighlight(player, false)`; the two colour calls are made in both directions (the colours stay the floor-item colour).
  After either, OC4's set is updated (add on true, remove on false) and the windows re-run OC1.
- **OC11 [L] Disassemble options: tint plus outline in the bad colour.** The option's object is the piece of furniture or building part the disassembly would remove (one option per kind). On `true`:
  `setHighlightColor(player, bad colour)`, `setOutlineHighlightCol(player, bad colour)`; then in both directions `setHighlighted(player, flag, false)`, `setOutlineHighlight(player, flag)` and
  `setOutlineHlAttached(player, flag)`; OC4's set is updated. If the option has no object nothing happens.
- **OC12 [L] Animal options: outline only.** The options that list an animal (the animal menu and the attach-to-tree list) set, on any change, `setOutlineHighlight(player, true)` and
  `setOutlineHighlightCol(player, 1, 1, 1, 1)` and reset the menu's remembered option so that the same call is made every render. They never turn the outline off: it ends because an animal is a moving
  object (OC19). One further option (the designation-zone viewer) sets a flag on the player, not an object highlight: out of scope.
- **OC13 [L] Debug menu.** In debug mode, the character options of the debug menu set tint and outline on each picked character in the floor-item colour, the focused one in the good colour, every render while
  the menu is visible. Debug only.

## Timed actions, windows and cursors of the shipped Lua

- **OC14 [L] The scrap timed action.** When the "scrap" kind of the moveable action starts: `setHighlightColor(player, bad colour)`, `setHighlighted(player, true, false)` on the object being scrapped, OC4's set
  updated. At stop and at perform: `setHighlighted(player, false)` and OC4's set updated. No outline. No other timed action in the shipped Lua sets a highlight (the pickup, place, rotate, repair, the
  build and craft actions, the harvest and fishing actions do not): checked by search. [S] gate: during a scrap of a stove `isHighlighted(0)` is true with colour (1, 0, 0, 1) from start to perform.
- **OC15 [L] The build/crafting window.** When a build window for a world object is created and the outline option is on, the object gets `setOutlineHighlight(true)`, `setOutlineHlAttached(true)` and
  `setOutlineHighlightCol(1, 1, 1, 1)`, with no player index (so all four players); when the window closes, `setOutlineHighlight(false)` and `setOutlineHlAttached(false)` (all players). No tint.
- **OC16 [L] Chop-tree cursor.** Every render of the cursor, for the tree on the square under the pointer when the chop is valid: `tree:setHighlighted(true)` (no player index: all players, one render). No colour
  call: the tree keeps its default colour (0.9, 1.0, 0.0, 1.0). The tree is then drawn in that colour (OH11 of the companion spec). Invalid: nothing.
- **OC17 [L] Remove-plant cursor.** Every render, for the removable plant, bush or wall vine on the square under the pointer when valid: `setHighlighted(true)` then `setHighlightColor(0, 1, 0, 1)` (no player index:
  all players, one render, green).
- **OC18 [L] Extinguish cursor.** Every render, for every fire object on the squares the cursor covers when the extinguish is valid and the player could see the square: `setHighlighted(true)`,
  `setHighlightColor(red, alpha 1)` (all players, one render).
- **OC19 [L, J] The pick-a-character cursor.** Every render, for the character under the cursor: `setOutlineHighlight(player, true)`, `setOutlineHighlightCol(player, 0, 1, 0, 1)`. A moving object (character,
  animal, zombie) keeps its outline for one frame only: at the end of each frame the game clears the player's outline of every moving object unless the outline was set during that frame's interface update or
  render. Lua that sets an outline on a character must set it again every frame (OC12 and OC19 do). Objects that are not moving objects (OC1 to OC11, OC14 to OC18) keep their flags until a script clears them.
- **OC20 [L] Cursors that do not highlight objects.** The destroy, moveable (pickup, place, rotate, scrap, repair), paint, paper, clean-blood, clean-graffiti, shovel, natural-floor, farming, select, walk-to,
  build and scythe cursors draw coloured floor tiles, ghost sprites or squares in the good or bad colour. They do not call the object highlight setters. (The ghost drawing is the cursor spec's.)
- **OC21 [L] The tutorial and the animal-track finder.** The tutorial scenario (the tutorial game mode only) tints and outlines objects it points at with `setHighlighted`, `setBlink(true)`,
  `setHighlightColor`, `setOutlineHighlight`, `setOutlineHlBlink(true)`, `setOutlineHighlightCol(white)` and optionally `setOutlineThickness`, and its floors with a green colour. The animal-track finder, while
  the player is looking for tracks, calls each found track's glow every tick: that sets (all players) the tint flag held, the colour white, and an outline in yellow; the stop call turns only the per-player outline
  off and leaves the tint flag. Neither is in the default game. `setBlink`, `setOutlineHlBlink` and `setOutlineThickness` are not in our class table today.
- **OC22 [L] Admin and debug tools.** The remove-item debug tool sets `setHighlighted(true)` on the floors of its selected rectangle every render tick; the entity debug panel sets a red held highlight on the selected
  entity; the brush and the zone and room editors use area highlights (`addAreaHighlight`, `addAreaHighlightForPlayer`: coloured floor rectangles, not object flags). Debug or admin only; the area highlights are the
  floor-marker spec's.

## Calls the game makes from its own code (not Lua)

All [J], source only; each needs its [S] gate.

- **OC23 Aiming at a window.** While a local player aims a ranged weapon with the reticle option, and the line of fire's nearest target list contains a window, the game sets on that window, every update,
  `setHighlightColor(0.8, 0.1, 0.1, 0.5)` and `setHighlighted(true)` (all players, one render). Half alpha: the tint is half the red, half the window's own picture. [S] gate: aim a pistol at a window with the reticle
  on: `isHighlighted(0)` true and `getHighlightColor(0)` = (0.8, 0.1, 0.1, 0.5) while aimed.
- **OC24 Zone highlights.** In multiplayer, a player who shows the non-PvP zones sees every object in those squares tinted in (1, 0.6, 0.6, 0.5) (blue (0.6, 0.6, 1, 0.5) inside a non-PvP zone); a player who shows
  the animal designation zones sees every object in a designated zone tinted (0.2, 0.2, 0.9, 0.8), the selected zone (0.2, 0.8, 0.9, 0.8); a debug client sees safehouse squares tinted (1, 0, 0, 1). The tint is set on
  all objects of each square at that square's draw. Rare; list only: not scheduled. [S] gate: a designation-zone view in a single player game tints the objects of a zone.
- **OC25 Debug window distance label.** A debug aim overlay highlights a window in the line of fire; debug only.

## Duration summary

| Kind | Flag | Lasts |
|---|---|---|
| Selected container (OC1) | tint held + outline | while the window is open, expanded and the container selected (set every tick) |
| Hovered container button (OC2) | outline | while the pointer is on the button |
| Floor-item row (OC5) | tint held + outline (OC6) | while the pointer is on the row or the row is selected; re-set each render |
| Key doors (OC7) | tint held | while the key's tooltip shows (set every tick) |
| Context menu option (OC8 to OC11) | tint held + outline | while the option is under the pointer; ends when the menu hides |
| Scrap action (OC14) | tint held | from action start to stop or perform |
| Build window (OC15) | outline | while the window is open |
| Cursors (OC16 to OC18) | one render | re-set every render while the cursor is over a valid target |
| Characters (OC19, OC12) | outline | one frame; the script re-sets it every frame |
| Aiming window (OC23) | one render | re-set every update while aimed |

All flags are per player except where a call has no player index (OC15 to OC18, OC21, OC23, OC24: all four). Nothing is saved or sent over the network: a client's highlights are its own.

## What differs in our engine today

1. `Key.setHighlightDoors` is a no-op (OC7). Gate G6.
2. The floor-item setter override (OC6) is not there: a floor item highlighted for a player keeps the engine default colour and no outline. Gate G3.
3. The outline is kept and not drawn (D545): OC1, OC2, OC5, OC10, OC11, OC12, OC15, OC19 show their tint only. The stock draws it (confirmed 2026-11-17, object-highlight OH15, [M]): the owner's belief is right. Gate G9 below has the numbers.
4. `setBlink`, `setOutlineHlBlink`, `setOutlineThickness` do not exist (OC21): the tutorial would raise. Gate G12.
5. The one-argument `setOutlineHighlight(flag)` sets all four players in the game's code [J]; the earlier stock probe answered inconsistently (`ui.object.highlight.002`). Gate G2.
6. The game's own calls (OC23, OC24) are not made.
7. Our client does not yet run the loot and inventory windows of the shipped Lua in the played game for every case (the loot window opens; the pane's hover and the floor rows are not run): the Lua side of
   OC1 to OC5 is the shipped Lua itself and needs only the setters, the options and a window run (G1, G4).

## Implementer task list and gates

Each gate says what a test must observe in our engine. A "stock probe" is queued as a harness task in `docs/plans/agent-queue.md` (OBJ-HIGHLIGHT-2 and H1 to H8).

1. **G1 pane: selected container** (OC1, OC3). Headless `pz-lua-classes` test with the shipped inventory page: select a container with the loot window expanded: after one tick `isHighlighted(0)` true, `getHighlightColor(0)`
   = the `objHighlightColor` option (also after changing the option), `isOutlineHighlight(0)` and `isOutlineHlAttached(0)` true with the outline colour packed from the same colour; collapse the window or select
   another container: all three false and `isHighlighted(1)` stays false throughout; with `doContainerOutline` off the outline stays false and the tint stays true. Live window run: the container's region in the
   picture within the tint gate of the companion spec (OH3/OH4) and the outline (G9) present.
2. **G2 the one-argument setters.** `setOutlineHighlight(true)` sets `isOutlineHighlight(0..3)`; `setHighlighted(true)` and `(true, false)` set all four players; `setHighlighted(0, true)` only player 0 (companion OH1, OH2):
   a unit test over each overload, after the stock probe H2 settles the open question.
3. **G3 floor-item setter** (OC6): after `setHighlighted(0, true, false)` on a floor item `getHighlightColor(0)` = (0.5, 1, 1, 1) and `isOutlineHighlight(0)` true, outline colour packed from (0.5, 1, 1, 1);
   after `setHighlighted(0, false, false)` the outline flag is false; the non-indexed forms do not change colour or outline; a map object (door) is unchanged by the same calls.
4. **G4 floor rows** (OC5): in the played game, with an item on the floor and the loot window open, the pointer on its row: the floor item's flags true for the window's player only; the pointer off: false after one render.
5. **G5 hover container button** (OC2): outline true, attached true, colour (0.5, 1, 1, 1), highlight flag false; leaving the button: all false; the selected container never takes this path.
6. **G6 key doors** (OC7): the loop of `Key.setHighlightDoors` as described, including the 20-square area, the seen test, the no-padlock rule and the clear; test with a scripted key and two doors.
7. **G7 menu options** (OC8 to OC11): a scripted menu with an option carrying a highlight function: the on and off calls happen on hover change, on hide and (first player) on pointer leave; the grab-corpse option puts
   (0.5, 1, 1, 1) tint and outline on the corpse; the disassemble option (1, 0, 0, 1) with attached; no highlight on the Grab list entries.
8. **G8 action and cursors** (OC14 to OC18): scrap sets (1, 0, 0, 1) from start to stop/perform; each cursor sets its flag every render and the flag reads false one render after the cursor stops; the build window
   outline for all four players, white.
9. **G9 the outline drawing** (companion OH12 and OH15): the outline is drawn for every outline flag of the player the picture is for, as the table of OH15 says: width in whole pixels by the game's zoom (3 at 0.25 to 1, 2 at 1.25 to 2.25, about 1.4 at 2.5) with one faint outer pixel of 0.2, colour `clamp(M * set + K)`, over the fog and the unseen black, over a character that stands behind the object and under one that stands in front. Window run `tools/parity/client_window/loot_highlight_window.py` against the stock's pictures of the same scene with `tools/parity/object_highlight_outline/measure.py`: the outline's alpha map within 0.1 of the stock's in 95 percent of the stock's outline pixels, the solid colour exact (+-2), the width as the table (+-0.35 pixel), no outline pixel inside the object's own silhouette; see queue OBJ-HIGHLIGHT-3.
10. **G10 one render** (companion OH10): a flag set for one render is drawn in exactly one picture per player when set once; in every picture when set each frame.
11. **G11 aiming window** (OC23), then **G12 the missing setters** (`setBlink`, `setOutlineHlBlink`, `setOutlineThickness`, with the blink alpha of companion OH13).
12. **G13 zone highlights** (OC24) last, only if multiplayer or designation zones are in the played game.

## Window results of ours (2026-11-17, harness author; ours only, no stock client; `tools/parity/client_window/window_checks.py`, runs in `.local/ui/ours_today/`, questions in `spec/QUESTIONS.md` "WINDOW-CHECKS")

| Gate | What was run | Result in ours |
|---|---|---|
| G6 key doors (OC7) | `window_checks.py key`: a key to each of 5 doors within 12 squares in turn, the pointer on the key's row of the inventory page, tooltip showing, then the pointer away | flag true during, false after, for every door tested; no other door set; colour (0.98, 0.56, 0.11, 1) set on all doors in the area (OC7's "whatever the key") and kept; the door beside the character is tinted in the picture (6,474 changed pixels in its box, 143 after) and returns to its own colour; four doors on unseen squares read true and show nothing (the picture has no tint on black) because ours has no seen test (`ui.object.highlight.015`, `.020`) |
| G7 menu options (OC8 to OC11) | right clicks at four heights on a low table with five tools in the inventory (`ui2`) | the menu held `Sit on ground`, `Walk to` only (no pickup, no disassemble entry), so no option with a highlight function was reachable; nothing raised (`ui.object.highlight.022`). A door picked at the same click gave `Door[Open Door]` (the menu opens with real input) |
| G8 scrap (OC14) | `ISMoveablesAction` for `scrap` made and started by hand on the counter and on a table | `start` raises (nil object in the action's property record); no flag set (`.022`) |
| G8 cursors (OC16 to OC18) | the chop-tree, remove-plant (bush, grass) and extinguish cursors made as the world menu makes them and set with `getCell():setDrag(c, 0)`, the pointer over the object | made and set without a Lua error; no highlight flag is ever set and no cursor is drawn: the engine does not call the drag object (`.021`) |
| G8 build window (OC15) | the entity UI's open-build-window call, with no object and with the counter | raises `BuildLogic.new is not implemented yet` (a missing class); no window (`ui.entity.buildwindow.001`) |
| Lua errors | `lua_errors` of every run | none beyond the raises above, which the harness catches and notes |

The loot page's close and collapse buttons and the zoom and window-size table of the outline are in `spec/render/object-highlight.md` OH16.

## Open (see `spec/QUESTIONS.md`, "OBJ-HIGHLIGHT callers")

`ui.object.highlight.001` is answered by OC1 and needs only the stock confirmation H1. `.004` is answered by this file; its stock confirmation is the probes H1 to H5. The remaining questions
(`.002`, `.003`, `.005` to `.008`) are narrowed by the companion spec's new rules and keep their probes.
