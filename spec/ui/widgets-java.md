# Engine-made widgets that the shipped Lua uses, and the engine primitives under Lua-made widgets

Ledger ids: ui.javaw.*, ui.cursor.*, ui.luaw.* (see `.local/ui-work/ledger-A.tsv` until merged)          Tier: exact (values and state), free (pixels)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/widgets-java.md"
Status: read from the game's source (or, where marked "Lua-owned", from the shipped Lua); oracle run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_A.py`) confirmed the rules marked in "Oracle results" and corrected V6, V8 and V13; the others stay source-only with the reason given there. Probes: `tests/oracle/ui/probes/A_javaw_*.lua`, `A_cursor_*.lua`, `A_luaw_*.lua`.

## Behaviour

The shipped Lua makes most widgets itself, but eight engine-made widget classes are created from Lua: `UITransition` (the hover fade clock, 13 uses), `MoodlesUI` (moodle panels, 7), `NewHealthPanel` (body health window, 2), `ObjectTooltip` with `Layout` and `LayoutItem` (item tooltip measuring, 2), `RadialMenu`
(1), `RadialProgressBar` (1), `UI3DModel` (1, drawing side left to the 3D spec), `VehicleGauge` (1), plus the text box `UITextBox2` (3) and the always-present `SpeedControls`, `Clock` and `ActionProgressBar` that Lua reaches through `UIManager`. All are engine elements (`element-tree.md`), so the generic rules apply
(creation, lists, update, input routing) unless a rule below says the widget replaces them. `UITransition`, `ObjectTooltip` and `RadialMenu` are specified in `windows-and-widgets.md` (W14, W2 to W4, W16 to W18); section A repeats only how Lua uses them. Section F lists the engine primitives under the Lua-made context menu, item tooltip and inventory drag-and-drop; section E extends the pointer rules of `windows-and-widgets.md` W6 and W7.

## Inputs

Section by section: the widget's constructor arguments from Lua, the options `moodleSize`, `fontSizeReal`, `actionProgressBarSize`, `tooltipFont`, `lockCursorToWindow`, the clock, the player's body damage and moodle levels.

## Outputs

Callback calls, widget state readable from Lua, pictures (compared at the render similarity floor).

## Rules

### A. How Lua uses the clocks and menus that are specified elsewhere

V1. **UITransition usage.** Shipped Lua gives each hover-animated widget one `UITransition` (`new()`), and each render does: `fade:setFadeIn(condition)` (condition true when the widget is hovered, selected or joypad focused), then `fade:update()`, then reads `fade:fraction()` as a blend factor (colour = base + step * fraction). That sequence is the contract
    of W14: with the default 100 ms ramp in and 200 ms ramp out, one `update()` per rendered frame, the shared clock advanced once per root render. Widgets using it: buttons, text entries, spin boxes, combo boxes, tab panels, volume controls, the chat window, the main-screen buttons. Source: shipped Lua call sites (class A) and E; probe A_widgets_transition.
V2. **ObjectTooltip usage.** `ObjectTooltip.new()` is created once per item tooltip and per item slot tooltip (`ISToolTipInv`, `ISToolTipItemSlot`) as a layout helper that is never added to the root list: Lua calls `setMeasureOnly(true)`, an item's `DoTooltip(tooltip)` fills `Layout` rows, then it calls `setMeasureOnly(false)` to draw. The sizes come from W4. Because the helper is not in the
    root list, it receives no update, no input and no render by the engine; Lua positions it with `setX`/`setY` and draws it by calling its own rendering. Source: E; probe A_widgets_layout.
V3. **ActionProgressBar (the timed-action bar).** One per local player (index 0 to 3), made by `UIManager.init`, reached with `UIManager.getProgressBar(i)` and set with `UIManager.trySetProgressBarValue(i, v)` (false if there is no bar), `getValue()` / `setValue(v)` (stored unclamped). It follows the game world (element-tree T28): it is drawn in its player's world-text pass.
    Initial state: value 1, not visible. Each frame before that player's world is drawn the bar updates: if the value is infinity (the "busy, unknown length" animation) it becomes visible, its animation progress grows by 0.02 times (real seconds since the last update times 60) and wraps to 0 above 1, and the hide delay is set to 2;
    otherwise if 0 < value < 1 it becomes visible and the hide delay is 2, else if it is visible and the delay is above 0 the delay counts down by one per update and the bar hides when it reaches 0 (measured: after the value is set back to 1 the bar is still visible after the first frame and hidden from the second). It also hides while "all UI visible" is off. When visible it is placed above the player: screen position of the player's feet in the view, minus the camera offset and the player's own offset,
    minus 128 pixels vertically, divided by the player's zoom, minus half the bar width horizontally and the full bar height vertically, minus (name tag height + 2) when the player has a name tag, plus the bar's own x/y offset (0 for the shipped bars). Size = the background picture `BuildBar_Bkg` times the option `actionProgressBarSize` (a float scale). Drawing: the background, then the fill picture `BuildBar_Bar` from x = 3 * scale, cut to the left `value` fraction of its width (for infinity: a window that grows from the left half then slides, by animation progress); drawn only when the bar is visible and "all UI visible" is on. Source: E; probe A_javaw_progressbar (state only; the bar is driven by a timed action in `context: world`).

### B. Engine widgets Lua creates with `new`

V4. **SpeedControls.** One per game (not made on a multiplayer client), reached by `UIManager.getSpeedControls()`. Speeds: 0 paused, 1 play, 2 fast (game multiplier 5), 3 faster (20), 4 wait (40); 5 is a command meaning "go back to the speed before the pause". `getCurrentGameSpeed()` returns 1 whenever the game is a multiplayer client or server, else the stored speed.
    `SetCurrentGameSpeed(n)`: when going from a running speed (above 0) to 0 it pauses sound and music and sets the music state `PauseMenu`; from 0 to a running speed it sets `InGame` and resumes sound and music; the game multiplier is set to 1 at once; for n = 0 the speed and multiplier before the pause are remembered (the multiplier it remembers is read after the reset, so it is always 1);
    n = 5 replaces n by the remembered speed and restores the remembered multiplier; the stored speed becomes n; then the highlighted icon is refreshed. `ButtonClicked(name)` (the button names are `Pause`, `Play`, `Fast Forward x 1`, `Fast Forward x 2`, `Wait`, `StepForward`): sets the game multiplier to 1 first, then: `Pause` toggles (running to 0, paused to 5); `Play` sets speed 1; `Fast Forward x 1` speed 2 and multiplier 5; `Fast Forward x 2` speed 3 and multiplier 20;
    `Wait` speed 4 and multiplier 40; `StepForward` (a button that exists only in debug builds) pauses if running, else sets speed 1 and runs exactly one frame: the next UI update marks the step, the update after pauses again. `Pause()` is `SetCurrentGameSpeed(0)`, `isPaused()` is speed == 0, `stepForward()` is the StepForward action (on a multiplayer client it sends the server command `/setTimeSpeed 0` instead). Icon state: the pause icon lit when speed 0, play when 1, fast when the true game multiplier equals 5, faster 20, wait 40.
    Layout (positions left to right, window pixels relative to the control): StepForward x = 1 (debug only), then each button at the previous button's x + width + 2, where every button is its picture size + 6 (3 pixels border) and its picture is drawn at (3, 3), one pixel lower while pressed. The control's move routine consumes the move and returns true. Hidden entirely during the tutorial. Source: E; probe A_javaw_speed (`context: world`).
V5. **NewHealthPanel (`NewHealthPanel.new(x, y, character)`).** A window shown by the health tab; starts invisible. `SetCharacter(c)` replaces the character. `getDamageStatusString()` returns the translated text of the key chosen from the character's overall health h (the remote body damage for a remote player in multiplayer): `IGUI_health_ok` when h = 100; then by h
    > 90 `IGUI_health_Slight_damage`; > 80 `IGUI_health_Very_Minor_damage`; > 70 `IGUI_health_Minor_damage`; > 60 `IGUI_health_Moderate_damage`; > 50 `IGUI_health_Severe_damage`; > 40 `IGUI_health_Very_Severe_damage`; > 20 `IGUI_health_Crital_damage` (the key is spelled so); > 10 `IGUI_health_Highly_Crital_damage`; > 0 `IGUI_health_Terminal_damage`; else `IGUI_health_Deceased`.
    Measured (run s5-probes-20261108T050658Z-7998f0, health set with `ReduceGeneralHealth`): 100 `OK`; above 90 `Slight damage`; above 80 `Very Minor damage`; above 70 `Minor damage`; above 60 `Moderate damage`; above 50 `Severe damage`; above 40 `Very Severe damage`; above 20 `Critical damage`; above 10 `Highly Critical damage`; above 0 `Terminal damage` (the English texts of the keys; `Deceased` at 0 not probed). The health bar to the right of the body picture is 256 pixels high; the empty part is `(100 - h) * 2.56` pixels truncated, filled from the bottom. Body pictures: `media/ui/BodyDamage/male_base.png` or `female_base.png` by the character's sex; 17 body-part overlays. The rest is drawing. Source: E; probe A_javaw_healthpanel (`context: world`, string thresholds via `setHealth`-style debug calls are not available: the probe reads the string at the current health only).
V6. **MoodlesUI.** `UIManager.init` creates 4 panels (one per local player slot) with `MoodlesUI.new()`; `UIManager.getMoodleUI(i)` returns panel i; `MoodlesUI.getInstance()` returns the **most recently created** panel; measured (oracle run s1-probes-20261108T041734Z-fdcc77) it is slot 0's panel in a one-player game, because the engine builds a fresh panel for a local player when the camera starts following that player's character (replacing the one from `init`). `MoodlesUI.wiggle(owner, moodleType)` does nothing on a dedicated server or when `owner` is not a local player or that player's panel is missing; else it sets that
    moodle's wiggle strength to 1. Wiggle: the strength decays each update by `strength * 0.04000002 / (lockFPS / 30)` and snaps to 0 below 0.01; the icon's horizontal offset is `sin(phase) * 15.6 * strength` pixels, phase advancing by `0.8 * (ms since last render / 33.3) * 0.5` per render. A moodle whose level changes starts its wiggle at strength 1; a moodle that newly appears is first placed 500 pixels below its slot and slides up:
    each update the slot position moves 15 percent of the remaining distance toward the desired position while it is farther than 0.8 pixel, then snaps. Slot spacing is `10 + icon size` pixels; icon size by option `moodleSize` (1 to 6): 32, 48, 64, 80, 96, 128 pixels (option 7 follows the font size option the same way). A moodle with level 0 has no slot (position 10000). Position and visibility of the panel come from W9. `setCharacter(c)` binds the panel to a character
    (and marks its moodles changed). Source: E; probe A_javaw_moodles (`context: world`; wiggle state is not readable from Lua, the probe checks that the calls succeed and reads panel positions).
V7. **RadialProgressBar (`RadialProgressBar.new(table, texture)`).** A round progress picture. `setValue(f)` clamps to 0..1; `getValue()`; `setTexture(t)` / `getTexture()`; `setColor(colourInfo)` (tint; default white, alpha 1). Rendering: nothing if disabled, invisible, the parent's draw-height cap refuses (element-tree T23(1)) or there is no texture. It does **not** call the table's `prerender` / `render` and does not draw
    children (its drawing replaces the generic render). Shape: the picture is cut into 8 triangles (octants) clockwise from 12 o'clock, octant k with vertices in picture fractions: 0 (0.5,0)-(1,0)-(0.5,0.5); 1 (1,0)-(1,0.5)-(0.5,0.5); 2 (1,0.5)-(1,1)-(0.5,0.5); 3 (1,1)-(0.5,1)-(0.5,0.5); 4 (0.5,1)-(0,1)-(0.5,0.5); 5 (0,1)-(0,0.5)-(0.5,0.5); 6 (0,0.5)-(0,0)-(0.5,0.5); 7 (0,0)-(0.5,0)-(0.5,0.5), using the same fractions as texture coordinates.
    With value v: octants 0 to (floor(8 v) - 1) are drawn whole; octant floor(8 v) is drawn partially: its edge vertex is the point where the ray from the centre at angle `v * 2 pi - pi/2` leaves the element rectangle (distance to the rectangle border computed from the element's width and height), with matching texture coordinate; v = 1 draws octant index 8 which does not exist, so all 8 whole; v <= 0 draws nothing. Vertices of whole octants are the fractions times the **texture's** width and height; the partial edge point uses the **element's** width and height (they agree when the element has the texture's size). Offset: scroll + absolute position + the texture's trim offset, unrounded. Source: E; probe A_javaw_radialbar (`P.shot`).
V8. **VehicleGauge (`VehicleGauge.new(texture, needleX, needleY, minAngle, maxAngle)`).** Width and height are the texture's size. The constructor does not take the Lua table: the shipped Lua calls `setTable` afterwards. `setValue(f)` stores min(f, 1) (no lower bound); `setTexture(t)`; `setNeedleWidth(n)` (default 45). Render (only if visible): generic render (callbacks, children), the texture at the origin, then a red (1, 0, 0, 1) line of thickness 1 (measured: it covers two pixel rows or columns in the frame, e.g. rows 7 and 8 for a horizontal needle at base y 8) from the needle base
    (needleX, needleY) to the tip, both relative to the element and truncated to integers after adding the absolute position. Angle in degrees: if minAngle < maxAngle: `minAngle + (maxAngle - minAngle) * value`; else `maxAngle + (maxAngle - minAngle) * (1 - value)`; tip x = needleX + needleWidth * cos(angle), tip y = ceil(needleY + needleWidth * sin(angle)). Screen y grows downward, so 180 to 0 degrees sweeps over the top. The shipped gauges: needle widths and angles are Lua data (180 to 0). Source: E; probe A_javaw_gauge (`P.shot`).
V9. **UI3DModel.** Out of scope for drawing (the 3D spec owns it); its Lua-visible members are listed so the coverage is complete: `setCharacter`, `getCharacter`, `setSurvivorDesc`, `setDirection`, `getDirection`, `setState`, `getState`, `setVariable`, `getVariable`, `clearVariable`, `clearVariables`, `setAnimate`, `setIsometric`, `setZoom`, `setXOffset`, `setYOffset`, `setOutfitName`, `setAnimSetName`, `setDoRandomExtAnimations`, `clothingItemChanged`, `reportEvent`. Generic element rules apply. Source: names from the Lua surface list; not examined further.

### C. The text box

V10. **`UITextBox2` member coverage.** Behaviour is in `input.md` I23 to I27. Member to rule: `focus`, `unfocus`, `isFocused`, `isDoingTextEntry`, `setDoingTextEntry`, `isIgnoreFirst`, `setIgnoreFirst`, `ignoreFirstInput` -> I23, I25; `setEditable`, `isEditable`, `setSelectable`, `isSelectable` -> I24; `SetText`, `getText`, `getInternalText`, `updateText`, `setMasked`, `isMasked`, `setMaxTextLength`, `getMaxTextLength`, `setForceUpperCase`, `getForceUpperCase`, `setOnlyNumbers`, `isOnlyNumbers`, `setOnlyText`, `isOnlyText`, `isTextLimit`, `putCharacter`
    -> I25, I26; `setMultipleLine`, `isMultipleLine`, `setMaxLines`, `getMaxLines`, `setWrapLines`, `setCentreVertically`, `toDisplayLine`, `getCursorLine`, `setCursorLine`, `getCursorPos`, `setCursorPos`, `selectAll`, `setSelectingRange`, `resetBlink`, `ClearHighlights`, `onKeyEnter`, `onKeyHome`, `onKeyEnd`, `onKeyUp`, `onKeyDown`, `onKeyLeft`, `onKeyRight`, `onKeyBack`, `onKeyDelete`, `pasteFromClipboard`, `cutToClipboard`,
    `copyToClipboard` -> I26; `onCommandEntered`, `onTextChange`, `onPressUp`, `onPressDown`, `onOtherKey`, `onLostFocus` -> I27 (these are the engine's calls into the table; the same names exist as Java methods that Lua may call directly, which run the same code); `setClearButton`, `hasClearButton`, `clearInput` -> I24; `setPlaceholderText`, `getPlaceholderText`, `setPlaceholderTextColor`, `setPlaceholderTextRGBA`, `setTextColor`, `setTextRGBA`, `setFont`, `setHasFrame`, `getHasFrame`,
    `getFrame`, `getFrameAlpha`, `setFrameAlpha`, `getInset`, `getStandardFrameColour` -> drawing only (the placeholder is shown while the text is empty, in the given colour, default grey 0.5, offset like the text). The frame is a nine-patch child (`media/ui/Box_*.png`, 5 pixel edges). `clearInput` empties the text and fires `onTextChange`. Source: E; probe A_input_textentry.

### D. (reserved)

### E. Pointer

V11. **Pointer modes (extends W6).** The operating-system pointer has three modes chosen each frame from the engine flags: shown (when the pointer-visible flag is on), hidden (flag off) and **captured** (when the option `lockCursorToWindow` is on, regardless of the flag). In captured mode the pointer is confined to the window: the pointer position is clamped into 0..window size each frame and corrected by moving the host pointer; the
    engine draws the pointer picture itself (W6). Switching away from captured mode restores the host pointer to the last known position. The picture `media/ui/cursor_white.png` is also installed as the host pointer image once, at the end of the main loading phase (hot spot 1, 1); the picture `cursor_blank.png` is loaded but never used in this build. `Mouse.setCursorVisible(b)` only sets the flag read by the next frame's host update.
    The flag is reset each frame from the display-cursor switch; the first player's aiming rule can clear it for that frame (W6). Source: E; probe A_cursor_flags.
V12. **Software pointer drawing (extends W6).** Drawn after the UI picture and the (refreshed) off-screen UI composite, before the debug overlay, at the pointer position minus (1, 1), at the picture's own size, white, alpha 1. It is not part of the UI list and not affected by fades. Source: E; probe A_cursor_flags (`P.shot` with the option set by the probe's environment; the option is not changed by the probe).

### F. Primitives under the Lua-made context menu, item tooltip and inventory drag and drop

These three are Lua. The table lists the engine calls each one makes (found by reading the shipped Lua) and the rule that fixes what the engine answers. A Rust engine that satisfies the rules runs the widgets unmodified.

V13. **Context menu (`ISContextMenu`)**: element rules T13 to T20 (root element, `bringToTop`, always visible by `setVisible`), keep-on-screen clamping of `setX`/`setY` (T34) with `getCore():getScreenWidth()` and `getScreenHeight()`, `getTextManager():MeasureStringX` and `getFontHeight` for sizes, `getMouseX`/`getMouseY` for hover and for `onMouseMove(0, 0)` calls, `getTimestampMs()` and `UIManager.getMillisSinceLastRender()` for the slide-in animation (single-menu and joypad variants), mouse wheel
    through the wheel routine (I16: `onMouseWheel(del)` returns true), `setForceCursorVisible(player == 0)` (I17, so the pointer stays visible while aiming), `getCore():setDisplayCursor(true)` while a menu is drawn (measured: the switch reads true while open) and the earlier value is restored when the menu hides (W6), `setCapture` is not used; close on a press outside comes from the menu root's `onMouseDownOutside` (I8; the shipped menu defines no right-button outside handler). Lua-owned numbers a harness can compare: minimum width 100, sub-menu opens to the right at x + width + 1 unless
    that would pass the screen width (then left of the parent at x - sub width - 1), a menu taller than the screen scrolls, the screen-edge clamp of T34. Probe A_widgets_contextmenu records placement; A_luaw_contextmenu_close records the close-on-outside-click sequence. Source: shipped Lua ISContextMenu.lua (class A) and E for the primitives.
V14. **Item tooltip (`ISToolTipInv`)**: draws only when no context menu is visible; position = pointer + (24, 24) while following the mouse; the item fills an `ObjectTooltip` helper (V2) in measure mode first; the tooltip's x is clamped to 0 .. screenWidth - width - 1 and y to 0 .. screenHeight - height - 1 (`getCore():getScreenWidth()`); with a joypad it sits at the player's screen left/top + 60 (`getPlayerScreenLeft/Top`, input I31); it avoids overlapping the hovered
    context menu row rectangle. Plain tooltips of buttons and lists (`ISToolTip`) use the same pointer + clamp pattern, `getCore():getOptionTooltipFont()` (W4) and `setConsumeMouseEvents(false)`, so they never take input; the owners that show them (`ISButton`, `ISScrollingListBox`, `ISTextEntryBox`) also call `setAlwaysOnTop(true)` on them and add them to the root list. Source: shipped Lua ISToolTipInv.lua, ISToolTip.lua (class A). Probe A_luaw_itemtooltip (`context: world`).
V15. **Inventory drag and drop (`ISInventoryPane`, `ISMouseDrag`)**: the drag state is Lua data (`ISMouseDrag.dragging`, the list of dragged items, and `ISMouseDrag.draggingFocus`, the pane that started it). The engine contributes exactly: the pressed/released/down state of the left button (`isMouseButtonDown(0)` is polled by the pane each update and the drag is abandoned when the button is no longer down), the press, move, release and
    release-outside routing with the coordinates of I5, I6 and I15 (the pane gets `onMouseMove` / `onMouseMoveOutside` with the pointer delta and `onMouseUp` or `onMouseUpOutside` wherever the button is released, because the pane defines `onMouseMoveOutside` and `onMouseUpOutside`; it does not use capture), `getMouseX`/`getMouseY`, and the root-list order for which panel is under the pointer when the button is released. Nothing in the engine knows about items being dragged; the only engine-side drag state is the first player's world
    drag object, which the manager clears when the right button is released (`input.md` I11). Source: shipped Lua ISInventoryPane.lua, ISMouseDrag.lua (class A) and E. Probe A_luaw_dragdrop (`context: world`, best effort: it finds a pane row through the pane's own item list).

## Oracle results (runs s1-probes-20261108T041734Z-fdcc77, s4-probes-20261108T044532Z-b38ed1, s5-probes-20261108T050658Z-7998f0, s6-probes-20261108T051831Z-a65a3e; checker `tests/oracle/ui/check_A.py`)

Verdicts: **verified** = every observable claim agreed, **partly** = what was measured agreed and the missing corner is named, **source-only** = not observed (reason given). Where an earlier statement was contradicted, the rule text above is the corrected one and the verdict is for the corrected rule. Measured numbers are those of the latest run named in the row.

| ledger id | verdict | measured / reason |
|---|---|---|
| ui.javaw.transition.001 | partly | Lua usage pattern; numbers measured under ui.widgets.transition.001 |
| ui.javaw.tooltiphelper.001 | partly | initial size 130x130 and measure-only measured (ui.widgets.layout.001); usage pattern is Lua |
| ui.javaw.progressbar.001 | partly | initial: follows world, value 1, hidden; value 0.5: visible, 32x8 (background picture at scale 1), x = 640 - 16; after value 1: visible for one more frame then hidden ['true', 'false', 'false', 'false', 'false']; infinity: visible / not observed: vertical placement formula, infinity animation window |
| ui.javaw.speed.001 | partly | ButtonClicked: Fast Forward x1/x2/Wait -> speed 2/3/4 and multiplier 5/20/40; Pause toggles; resuming restores the SPEED (4) but the multiplier stays ~1 (0.80, not 40) / not observed: sound/music state changes, multiplayer value |
| ui.javaw.speed.002 | partly | stepForward from pause: speed 1 after one frame, paused again after 3 / not observed: button layout |
| ui.javaw.health.001 | partly | health 100 'OK'; 99/95 'Slight damage'; 85 'Very Minor'; 75 'Minor'; 65 'Moderate'; 55 'Severe'; 45 'Very Severe'; 30 'Critical'; 15 'Highly Critical'; 5 'Terminal' (ranges as in V5); panel starts invisible 149x303 / not observed: exact boundary values (health set with ReduceGeneralHealth reads +0.0009), 'Deceased' |
| ui.javaw.health.002 | source-only | bar fill needs a health value change; probe rewritten (A_javaw_healthpanel health_* rows) |
| ui.javaw.moodles.001 | verified | getInstance() is slot 0's panel in a one-player game: the engine replaces the followed player's panel with a new one when the camera character is set, so the newest panel is player 0's (the pre-run rule said slot 3's; corrected) |
| ui.javaw.moodles.002 | partly | panel placement for 1 player: x = sw' - (10 + width) with sw' = sw/2 for slot 2; y only moved for slots 2,3 (= sh/2 + 24); only slot 0 visible; width 32 with moodleSize option 7 (follows the font size) / not observed: wiggle constants (not readable from Lua) |
| ui.javaw.radialbar.001 | partly | setValue(2)->1, setValue(-1)->0; the table's prerender/render were called 0 times while the bar rendered / not observed: octant shape (shots exist but need a reference image) |
| ui.javaw.radialbar.002 | source-only | shots exist but need a reference image per value |
| ui.javaw.gauge.001 | verified | size = texture size (25x23) |
| ui.javaw.gauge.002 | verified | needle base (8,8) width 20: 180->0 sweep: value 0 points left, 0.5 up, 1 right, 1.5 same as 1 (cap), -0.5 down (no lower bound); 0->180 sweep mirrored; the red line is 2 pixels thick in the frame (rule said 1) |
| ui.javaw.uimodel.001 | partly | member list from surface.txt |
| ui.javaw.textbox.001 | partly | member to rule mapping; behaviour measured under ui.input.text.* |
| ui.cursor.mode.001 | source-only | needs the lockCursorToWindow option on (second settings profile) / needs option lockCursorToWindow on (second settings profile) |
| ui.cursor.soft.001 | source-only | the option-on shot is missing; with the option off the frame shows no engine-drawn pointer (as specified) / needs option lockCursorToWindow on |
| ui.luaw.contextmenu.001 | verified | menu 170x140 for 4 options of height 35; the row under the pointer is selected and the click runs it and closes the menu; a left press outside closes it, a right press outside does not; placement clamped to the screen (x 1275 -> 1110 = 1280-170; y 715 -> 510 = 720-210); the display-cursor switch is ON while open (display=True) |
| ui.luaw.itemtooltip.001 | verified | tooltip at pointer + (24,24); right/bottom clamp to screen - size - 1 (x 1051, y 644); the corner case is moved further by the overlap-avoidance (1041,608) |
| ui.luaw.dragdrop.001 | source-only | the inventory page is collapsed in the test world (title bar only); a row was found (hover index 1) but the press started no drag (dragging=false): the pane is not interactive while collapsed or needs a different press (needs a non-collapsed page) |
| ui.census.names.001 | partly | spec/ui/call-census.md; .local/ui-work/missing-names.tsv; 12 names given rules (J20, J21, I32, T39, W21), 232 listed with the spec that owns them |

## Names found by the call census (all names of the input, UI, radio, vehicle and Lua-helper classes)

Source: `spec/ui/call-census.md` (1,601 engine names the shipped UI Lua calls) minus the names already in the spec/ui files (`.local/ui-work/missing-names.tsv`). Columns: receiver class (or `(global)`), the names, how many of the 43 census screens call them (min-max), and where the behaviour is. `sim API` means a simulation getter or setter that the UI only reads or calls; its behaviour belongs to the simulation spec named.

| class | names | screens | covered by |
|---|---|---|---|
| Key | setHighlightDoors | 27-27 | sim API getter, behaviour in the item specs |
| Clothing | isFavouriteRecipeInput | 2-2 | sim API getter, behaviour in the item specs |
| Food | isFavouriteRecipeInput | 2-2 | sim API getter, behaviour in the item specs |
| HandWeapon | isFavouriteRecipeInput | 2-2 | sim API getter, behaviour in the item specs |
| InventoryContainer | isFavouriteRecipeInput | 2-2 | sim API getter, behaviour in the item specs |
| Literature | isFavouriteRecipeInput | 2-2 | sim API getter, behaviour in the item specs |
| Key | getCategory | 1-1 | sim API getter, behaviour in the item specs |
| IsoPlayer | getJoypadBind, isIgnoreContextKey | 3-11 | J21 |
| WorldMapStreetsV1 | setMouseOverStreet | 6-6 | world map API (map spec); pointer-over street set by the map element |
| CraftRecipeData | getDataForInputScript, getFirstManualInputFor | 1-2 | sim API getter, behaviour in the crafting spec |
| HandcraftLogic | autoPopulateInputs, getInputCount, getManualSelectInputScriptFilter, getSatisfiedInputItems, isInputSatisfied, isManualSelectInputs, setManualSelectInputs, shouldShowManualSelectInputs | 1-2 | sim API getter, behaviour in the crafting spec |
| InputScript | allowDestroyedItem, allowFrozenItem, allowRottenItem, dontAllowFrozenItem, getAmount, getConsumeFromItemScript, getCreateToItemScript, getIntAmount, getIntMaxAmount, getMaxAmount, getResourceType, hasFlag, isAutomationOnly, isCookedFoodItem, isDamaged, isEmptyContainer, isFull, isHeadPart, isItemCount, isKeep, isNotDull, isNotWorn, isSharpenable, isTool, isUncookedFoodItem, isUndamaged, isUsesPartialItem, isVariableAmount, isWholeFoodItem, isWorn, mayDegrade, mayDegradeHeavy, mayDegradeLight, mayDegradeVeryLight, notEmpty, notFull, sharpnessCheck | 1-2 | sim API getter, behaviour in the crafting spec |
| CraftRecipe | getInputs | 1-1 | sim API getter, behaviour in the crafting spec |
| CharacterJoypadAxis2dBinding | findBindings | 1-1 | J20 |
| CharacterJoypadButtonBinding | findBindings | 1-1 | J20 |
| CharacterJoypadButtonBinding | getAxisMinThreshold, isAxisMaxThresholdInfinity | 1-1 | J20 |
| Keyboard | initKeyNames | 1-1 | I32 |
| TemplateText | RegisterKey | 1-1 | not behaviour (Lua-side helper) |
| HaloTextHelper | addTextWithArrow | 8-8 | not behaviour (Lua-side helper) |
| IsoPlayer | createKeyRing | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| XuiLuaStyle$XuiBoolean | getLuaTableKey | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| XuiLuaStyle$XuiDouble | getLuaTableKey | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| XuiLuaStyle$XuiFontType | getLuaTableKey | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| XuiLuaStyle$XuiTranslateString | getLuaTableKey | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| (global) | ZombRand, ZombRandFloat, checkSaveFolderExists, copyClothingItem, createRegionFile, fileExists, getCheatTypes, getContainerOverlays, getDebug, getHairStylesInstance, getLotDirectories, getMapInfo, getOnlinePlayers, getPuddlesManager, getSearchMode, getTileOverlays, getZomboidRadio, instanceItem, isDebugEnabled, isDemo, isMultiplayer, isQuitCooldown, isSystemMacOS, sanitizeWorldName, setSpawnRegion | 1-27 | sim/core API getter or setter, behaviour outside the UI specs |
| CharacterProfessionDefinition | getCharacterProfessionDefinition | 15-15 | sim/core API getter or setter, behaviour outside the UI specs |
| RainManager | isRaining | 3-3 | sim/core API getter or setter, behaviour outside the UI specs |
| Translator | getMoveableDisplayName | 2-2 | sim/core API getter or setter, behaviour outside the UI specs |
| Basements | getAPIv1 | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| CGlobalObjects | registerSystem | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| CreditsRole | getTranslatorCreditsList | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| DesignationZoneAnimal | getAllZones | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| ItemPickerJava | fillContainer | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| MapItem | getSingleton | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| ModData | getOrCreate | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| SGlobalObjects | getSystemCount, registerSystem | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| SurvivalGuideEntry | getAll | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| VehicleType | getTypeFromName | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| XuiManager | GetDefaultSkin | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| MapGroups | createGroups, getNumberOfGroups | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| BasementsV1 | addAccessDefinitions, addBasementDefinitions, addSpawnLocations, registerBasementSpawnLocation | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| PerformanceSettings | getFogQuality, getPuddlesQuality, getViewConeOpacity, getWaterQuality, setViewConeOpacity | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| SurvivalGuideEntry | getCategoryImage, getDescription, getSubCategory, getTitle | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| PropertyContainer | unset | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| DebugType | debugln, printStackTrace, warn | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| ErosionConfig | getDebug | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| ErosionConfig$Debug | getEnabled | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| ErosionMain | getConfig | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| ErosionSeason | getDawn, getDusk | 1-1 | sim/core API getter or setter, behaviour outside the UI specs |
| SGlobalObjectSystem | setModDataKeys, setObjectModDataKeys, setObjectSyncKeys | 1-1 | sim API (global objects), not UI |
| DynamicRadioChannel | setAirCounterMultiplier | 1-1 | sim API (radio simulation state read or set by the UI), behaviour in the radio spec |
| RadioScriptManager | AddChannel | 1-1 | sim API (radio simulation state read or set by the UI), behaviour in the radio spec |
| ZomboidRadio | getRandomFrequency | 1-1 | sim API (radio simulation state read or set by the UI), behaviour in the radio spec |
| DeviceData | generatePresets, getBaseVolumeRange, getDeviceName, getIsHighTier, getIsTelevision, getIsTwoWay, getMaxChannelRange, getMediaType, getMicRange, getMinChannelRange, getTransmitRange, getUseDelta, setBaseVolumeRange, setDeviceName, setIsBatteryPowered, setIsHighTier, setIsPortable, setIsTelevision, setIsTwoWay, setMaxChannelRange, setMediaType, setMicRange, setMinChannelRange, setRandomChannel, setTransmitRange, setUseDelta | 1-1 | sim API (radio simulation state read or set by the UI), behaviour in the radio spec |
| MediaData | addLine, setAuthor, setExtra, setSubtitle, setTitle | 1-1 | sim API (radio simulation state read or set by the UI), behaviour in the radio spec |
| VehiclePart | createSignalDevice, createSpotLight, createSpotLightColor, getContainerCapacity, getDoor, getInventoryItem, getItemType, getVehicle, getWheelIndex, setContainerContentAmount, setInventoryItem, setRandomCondition | 1-1 | sim API (vehicle simulation state read or set by the UI), behaviour in the vehicle spec |
| BaseVehicle | getChoosenParts, getPartById, getScript, getSquare, getVehicleType, isCreated, isGoodCar, setEngineFeature, setTireRemoved | 1-1 | sim API (vehicle simulation state read or set by the UI), behaviour in the vehicle spec |
| VehicleDoor | isLocked, isOpen, setLockBroken, setLocked, setOpen | 1-1 | sim API (vehicle simulation state read or set by the UI), behaviour in the vehicle spec |
| VehicleType | getBaseVehicleQuality | 1-1 | sim API (vehicle simulation state read or set by the UI), behaviour in the vehicle spec |
| (global) | colorToTable, copyTable, instanceof, isTable, mergeTable, typeof | 1-43 | Lua bridge helper (spec/lua-bridge), not UI behaviour |
| (global) | screenToIsoX, screenToIsoY | 21-21 | projection spec (spec/render/projection.md) |
| PZMath | clampFloat, clamp_01 | 2-4 | maths helper (clamp), not UI behaviour |
| SystemDisabler | getUncappedFPS | 2-2 | W21 |
| PerformanceSettings | getLightingFPS, getUIRenderFPS, isFramerateUncapped | 1-1 | W21 |
| ItemCodeOnCreate | onCreateBrochure, onCreateBusinessCard, onCreateCatalogue, onCreateComicBook, onCreateComicBookRetail, onCreateDoodle, onCreateDoodleKids, onCreateFabricRoll, onCreateFlier, onCreateGasMask, onCreateGenericMail, onCreateHairDyeBottle, onCreateHottieZ, onCreateIDCard, onCreateIDCardFemale, onCreateLetterHandwritten, onCreateLipstick, onCreateLocket, onCreateOldNewspaper, onCreatePaperwork, onCreatePhoto, onCreatePopBottle, onCreatePostcard, onCreateRecentNewspaper, onCreateSewingPattern, onCreateSodaCan, onCreateStockCertificate, onCreateSubjectBook, onCreateSubjectMagazine, onCreateTVMagazine, onCreateVeryOldPhoto | 1-1 | item OnCreate callback, behaviour in the item specs (called when an item is created) |
| (global) | getISUIStackTrace | 8-8 | T39 |

## Quirks

Q-v-1 (V6) `getInstance` returns the last created panel. Q-v-2 (V4) the multiplier remembered at pause is always 1. Q-v-3 (V7) the radial bar skips the table's render callbacks. Q-v-4 (V3) a bar lingers two updates after the value leaves 0..1. Registry rows to be added when tagged.

## Ranges and edge cases

- `RadialProgressBar:setValue(2)` clamps to 1; `VehicleGauge:setValue(-1)` is accepted (below the minimum angle).
- `UIManager.getProgressBar(i)` for i outside 0..3 raises a Lua error (array access); use 0..3.
- The speed control's `getCurrentGameSpeed()` is 1 in multiplayer even while the server is paused.

## Randomness

None.

## Lua-visible API

`RadialProgressBar`: `new(table, texture)`, `setValue`, `getValue`, `setTexture`, `getTexture`, `setColor`. `VehicleGauge`: `new(texture, needleX, needleY, minAngle, maxAngle)`, `setValue`, `setTexture`, `setNeedleWidth`. `ActionProgressBar`: `getValue`, `setValue`. `SpeedControls`: `Pause`, `SetCorrectIconStates`, `SetCurrentGameSpeed`, `getCurrentGameSpeed`, `isPaused`, `stepForward`, `ButtonClicked`. `NewHealthPanel`: `new(x, y, character)`, `SetCharacter`, `getDamageStatusString`, `setMovable`, `Nest`.
`MoodlesUI`: `new`, `getInstance`, `wiggle(owner, moodleType)` (static), `setCharacter`. `Clock`: `isDateVisible`, `resize`. `UI3DModel`: see V9. `UITextBox2`: see V10. `UIDebugConsole` (`addOutput`, `ProcessCommand`, `levenshteinDistance`, `setMovable`, `Nest`, `onOtherKey`): the debug console, not examined.

## Harness

Harness name `ui_widgets` (shared with `windows-and-widgets.md`). Probes: `A_javaw_*.lua`, `A_cursor_*.lua`, `A_luaw_*.lua`.

## Examined / not examined

Examined (source): `RadialProgressBar`, `VehicleGauge`, `ActionProgressBar`, `SpeedControls` (not its button class beyond layout), the `NewHealthPanel` string and bar, the `MoodlesUI` Lua-visible API and wiggle/slot constants, the pointer mode code of the display layer, the shipped Lua of the context menu, the item tooltip and the inventory pane for the engine calls they make.
Not examined: the drawing of the moodle icons (backgrounds, pulses, colours: `MoodleTextureSet` and the drawing methods), the 17 body-part overlay classes and their hit areas, the clock widget (`Clock`: formats, date, 12/24 hour option), the debug console, the nine-patch frame class, `UI3DModel` internals, the exact fill window for the infinite progress animation of V3, the old Java window class that `NewHealthPanel` extends (title bar, close button, drag), the `HUDButton` hover/click states of the speed buttons, the tooltip text contents (`DoTooltip` of items, Lua), the inventory pane's own hit areas and layout (Lua).

Source-only after oracle run s1-probes-20261108T041734Z-fdcc77, with the reason: V5 thresholds other than 100 (probe extended with `setOverallBodyHealth`), V6 wiggle constants (not readable from Lua), V7 octant shape (shots need a reference image), V11 and V12 (need the option `lockCursorToWindow` on), V15 (the first probe pressed on the pane header and started no drag; fixed to find a row through the pane's hover index), V3 vertical placement.

Final counts after oracle run s6-probes-20261108T051831Z-a65a3e (this spec's ledger rows): 5 verified, 11 partly measured, 5 source-only. Source-only rows are those the oracle host cannot reach (controllers, world tooltip objects, tutorial and follow-game-world elements, the captured pointer mode, engine-error paths, pixel cull constants, the inventory drag with a collapsed page) or that no probe observes yet; each row's reason is in the table above.
