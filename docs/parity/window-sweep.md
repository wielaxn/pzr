# Window sweep: the in-game windows of the shipped Lua, stock against ours (2026-11-16)

Task WINDOW-SWEEP (owner report 2026-11-16: "normal windows can break", the Fitness window with panels laid out wrongly, texts missing their arguments, backgrounds too
transparent). Implementer, Track C: the script text is public API only; the stock's values are those of its own runs.

## How it is measured

One script, `tests/oracle/ui/windows/windows_body.lua`, runs on both games:

- **stock:** `python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label windows --script tests/oracle/ui/windows/windows_a.lua`
  (the probe mod, hidden gamescope, silent, scratch profile; result in `.local/ui/windows-*/`);
- **ours:** `python3 tools/parity/client_window/windows_sweep.py [--only a,b]` (the window client on a private Xvfb with `-nosound`, driver
  `tests/oracle/ui/windows/windows_driver.lua`, mouse and pictures asked of the harness the way the probe mod asks them);
- **compare:** `python3 tools/parity/client_window/windows_compare.py STOCK_DIR OURS_DIR [--only a,b]` (element tree row by row: class, position, size, absolute
  position, visibility, anchors, text, colours, texture sizes; each window's picture cropped to the window's box and compared with `tools/imgdiff.py`, heatmaps in
  `.local/reports/windows/`). Exit 0 only when every window is equal.

Both play the creation screens with the Carpenter profession, wait for the world and then: open each window the way the game's Lua opens it (a catalog of 24 entries, the
HUD's eight buttons pressed with the real mouse, the Health tab and the Fitness window by mouse, six panels that fail in their callbacks), and take a picture of the whole
screen of each **over a plain pattern of ten colour bars** (a cover panel added under the window), because the world behind a window differs between two games (another
house, the weather) and a picture over it cannot be compared. Over the bars every pixel of a translucent window is a measure of its blend. The stock's golden rows and
pictures are in `.local/golden/windows/` (never committed). The mouse rests at the same place before each window.

## Result

32 windows and flows (the rows below, counting the tabs, the HUD buttons and the gallery windows one by one). **Equal 18, differs 10, does not open (cleanly) in ours 3, not comparable 1.**

| Window | How it is opened | Status | What differs, and the cause |
|---|---|---|---|
| Fitness window | Exercise button of the Health tab (a direct call, then the real mouse, then a second open) | **equal** (element tree 10 of 10, every text, picture 0.0 percent over the bars; 1.8 percent when the Health tab's outline is behind it) | Was: the exercise list 169 wide against 220, no "Regularity" bar, "(Requires )" with no item, a Lua error on every frame. Cause: `Fitness` answered nothing to `getRegularity`, `getCurrentExeStiffnessTimer`, `getCurrentExeStiffnessInc`, `getRegularityMap` and the global `getItemDisplayName` answered nothing. Fixed (below). |
| Protection tab | HUD health button, tab | equal picture (0.0 percent) | the tree differs in 9 of 106 elements, all the Info page's widths that follow the random name and beard of the character |
| Temperature tab | tab | equal picture (0.0 percent) | same |
| Health tab | HUD health button | **differs** | body panel 256 by 256 in ours, 149 by 303 in the stock; ours draws no body outline, health bar or heart; the window is 388 by 342, the stock's 281 by 389: `ui.health.newpanel.size.001` |
| Info tab, Skills tab | tab | differs | owned by task SKILLS-TAB (not touched here) |
| Inventory pane | `getPlayerInventory` (expanded) | equal but for the world's content | 2 elements: the scroll bar's height (the pane holds other items) and the key ring's name |
| Loot pane | `getPlayerLoot` (expanded) | equal (tree 1 of 1, picture 0.3 percent) | |
| Context menu (made by the script) | `ISContextMenu` | **equal** | |
| Modal dialog | `ISModalDialog` | **equal** | |
| Text box | `ISTextBox` | **equal** (0.45 percent: the caret) | |
| Rich text modal | `ISModalRichText` | **equal** | |
| Tooltip | `ISToolTip` | **equal** (tree; the 13 percent of the picture is the stock's red ERROR counter in its corner) | |
| Gallery: buttons, labels, tick boxes | collapsable window with children | **equal** | |
| Gallery: list box, text entry, combo box, rich text | | **equal** | |
| Gallery: tab panel | | **equal** | |
| Gallery: alpha (nested translucent panels, a faded panel, `drawRect`, `drawTextureScaled`, `drawText`, `ISImage` with alpha) | | **equal** (0.0 percent): the painter's blending is the stock's | |
| Gallery: resize with anchors | | **equal** | |
| HUD sidebar | `ISEquippedItem` | equal tree (12 of 12) | the build button shows its on and off picture by state |
| Inventory button, map button | real mouse | equal | |
| Health button | real mouse | differs | the Health tab above |
| Crafting window | HUD button 5 | **does not open** | `HandcraftLogic.new` is not implemented: `ui.windows.craft.001` |
| Building window | HUD button 6 | **does not open** | `BuildLogic.new` is not implemented: `ui.windows.craft.001` |
| Stove, search and animals buttons | HUD buttons | differs | the stock opens nothing at this state; ours opens windows (animals) or raises `getSearchModeForPlayer` / `setDouble` errors: `ui.windows.search.001` |
| World map | `ISWorldMap.ShowWorldMap` | **does not open cleanly** | 94 of 118 elements differ; two Lua errors on every frame (`initDefaultAnnotations`, `joyfocus`): `ui.windows.worldmap.001` |
| Item tooltip | `ISToolTipInv` for an axe | differs | 105 by 38 in ours, 221 by 123 in the stock: the item's tooltip layout is not filled in: `ui.itemtooltip.001` |
| Inventory item context menu | `ISInventoryPaneContextMenu` | not comparable | the probe got no item row in ours: `ui.windows.invcontext.001` |
| Root list at the start | `UIManager.getUI()` | differs | the stock has 25 roots, ours 12: the engine's own `ActionProgressBar` (4), `Clock`, `MoodlesUI` (4), `ObjectTooltip`, `SpeedControls`, `UIDebugConsole` and one hidden 1,145 by 659 element are missing in ours: milestone B6 |
| Health tab by the real mouse (hover over the body, four places) | | differs with the Health tab | the same cause |

The text measures (`getTextManager():MeasureStringX` and `getFontHeight` of seven fonts), the `getText` calls with arguments (`IGUI_StiffnessIn`,
`IGUI_FitnessNeedItem`), the body part names and the item display names are the same on both sides (rows `text_measures`, `text_args`, `body_parts`).

## What the owner's report was

1. **The Fitness window.** The wrong list width, the missing item names and the missing regularity bar are the three missing answers above (names of the engine that the
   window's Lua calls, which ours gave as nothing). Fixed, and the window now equals the stock's. The picture of the owner (panels overlapping the character window,
   clipped at its edge, no tab bar) was not reproduced with either the old or the new tree in any run; the old tree's window raised one Lua error on every frame, and
   the stock keeps an unpaired clip for the rest of the frame (measured), so a window that stops in the middle of its drawing is the likely start of it.
2. **"The whole interface breaks when the Health menu opens".** Not reproduced on this tree: the Health tab opened by the HUD button with the mouse, the mouse moved over
   it and the Fitness window opened from it raise no Lua error and the other windows keep drawing and answering (live test `window_sweep`). One element's failing callback
   does not stop the others, as in the stock: six panels, one failing in `update`, `prerender`, `render` after a clip was set and `render` after it was cleared, were
   called the same number of times and drawn the same way on both sides (the stock's unpaired clip hides what is drawn after it in that frame and is gone in the next, ours
   the same). The engine's callback errors are kept (not printed one by one at the end of a run any more: the client prints each distinct one with its count, up to 40).
3. **Transparency.** Ten windows (the gallery with its nested translucent panels among them) are pixel-equal to the stock's over the colour bars (0.0 percent of pixels differ by more than 16 of 255). The
   painter's blending, the windows' backgrounds and borders, nested translucent panels, `drawRect`, `drawTextureScaled` and text with alpha are the stock's. The dark,
   see-through look of the Fitness window in the pictures is therefore what the stock draws for the same window; what the pictures showed besides it came from the
   half-drawn window and from the world behind it.

## Not done (each in QUESTIONS "Window sweep", the queue and the roadmap log)

`ui.health.newpanel.size.001`, `ui.fitness.stiffness.001`, `ui.itemtooltip.001`, `ui.windows.craft.001`, `ui.windows.search.001`, `ui.windows.worldmap.001`,
`ui.windows.invcontext.001`, HUD pieces (milestone B6). Windows not tried: those that need a state the script does not make (safe house, vehicle, radio, farming,
generator, camping, the admin and debug panels other than the Debug Menu, the multiplayer panels).

## Gates

- `crates/apps/client/tests/window_sweep.rs` (3 tests, about 12 seconds): the Health tab opened with the HUD button and the mouse and the Fitness window opened from it
  raise no Lua error and call no missing name of the body classes; six panels with failing callbacks are all called the same number of times and the errors are the
  script's; the Fitness window's element tree, its texts and the Fitness values against `.local/golden/windows/mod_output.jsonl` (skipped without it).
- Pictures: `python3 tools/parity/client_window/windows_compare.py .local/golden/windows OURS --only fitness_again,context_menu,modal_dialog,text_box,rich_text_modal,gallery_buttons,gallery_lists,gallery_tabs,gallery_alpha,gallery_resize` exits 0 (ten windows).
