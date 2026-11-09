# UI input: mouse, wheel, keyboard, text entry, key bindings, capture, double click

Ledger ids: ui.input.* (see `.local/ui-work/ledger-A.tsv` until merged)          Tier: exact (event sequence and arguments)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/input.md"
Status: read from the game's source; oracle run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_A.py`) confirmed the rules marked PASS or PARTIAL in "Oracle results", corrected I11 (held-button events) and I12 (handler lookup); the remaining rules stay source-only with the reason given there. Probes: `tests/oracle/ui/probes/A_input_*.lua`.
Rules not observable from Lua in the stock client (world picking, tutorial control loss) are marked "not probed".

## Behaviour

Each frame the engine samples the mouse and keyboard once, derives edge events (pressed, released, held, wheel, moved) from the difference to the
previous sample, offers them to the UI tree front to back, and passes whatever the UI did not take to the game as Lua events and world clicks. The
UI answers per element through Lua callbacks whose boolean result says "I handled it". Text typed into a focused text box bypasses the key events.
Key bindings are a table of names to key codes kept by the engine and filled by shipped Lua. Controllers are in `spec/ui/joypad.md`.

Terms. *Window pixels* are the engine's UI pixel coordinates, origin top-left, y downward, the same numbers `getMouseX()` and `getMouseY()` return. A
*key code* is the LWJGL 2 keyboard scan code number listed in the key code table at the end of this spec (for example `Keyboard.KEY_J` in Lua). Mouse buttons used as key codes are 10000 plus the button number (left 10000, right 10001, middle 10002, and
so on). *Root routing* is the pass over the root list; *element routine* is what one element does with an event (sections B and C).

## Inputs

The mouse sample (position, button states, wheel), the keyboard sample, the root list and trees (`spec/ui/element-tree.md`), the key binding table, the
text-entry focus, the clock, the option "lock cursor to window" (`windows-and-widgets.md`).

## Outputs

Lua callbacks on element tables, Lua events (`OnMouseDown` and the rest, section D and F), changes of text boxes, world click calls.

## Rules

### A. Sampling and frame order

I1. **Order inside a frame.** In the per-frame logic: mouse sample refreshed; keyboard sample refreshed (key events fired here, F1); controller sample refreshed
    (`joypad.md` J1); the UI update (`element-tree.md` T19), which contains mouse routing; then the world and game-state update. Later in the same frame,
    after drawing, the text-entry key queue is processed (I22). Mouse and keyboard samples are state snapshots: a press and release that both
    happen between two samples is not seen as a press (unspecified whether the host layer latches it; a probe must hold a button for at least
    two frames). Source: E; probe A_input_keyboard_events.
I2. **Mouse sample.** `getMouseX()`/`getMouseY()` are the window pixel position at the sample (integers; y is flipped from the host's bottom-origin
    value: y_ui = windowHeight - y_host - 1). `getMouseXScaled()`/`getMouseYScaled()` are x and y multiplied by the first player's view zoom and truncated
    (the position in world-view pixels). Measured (run s4-probes-20261108T044532Z-b38ed1): a host pointer at window column x and top-origin row y reads `getMouseX() = x` and `getMouseY() = y - 1` ((10,20) reads (10,19); (333,444) reads (333,443); (1279,719) reads (1279,718); `getMouseXScaled/YScaled` equal them at zoom 1); the harness therefore moves to row y + 1 to read y. `setMouseXY(x, y)` moves the host pointer to window pixel (x, y) (y flipped back with the off-screen height of
    player 0). A button is *down* when its state is set, *pressed* when it is down now and was not at the previous sample, *released* when it is not
    down now and was at the previous sample. `isMouseButtonDown(n)`, `isMouseButtonPressed(n)` expose these (n: 0 left, 1 right, 2 middle).
    The time of the last pointer activity (movement, wheel, or any button change) is kept for the controller/mouse mode test (`joypad.md` J12).
    Source: E; probe A_input_mouse_state.
I2b. **Wheel.** The wheel value of a frame is the signed notch count the host reported since the previous sample and is cleared when read
    by the sample. Measured (oracle run s1-probes-20261108T041734Z-fdcc77): one notch is exactly +1 or -1 (`OnMouseWheel(1)` for the harness's `P.wheel(1)`, whose callback argument `del` is -1). Source: E; probe A_input_wheel (the unit is measured, not assumed).

### B. Root routing of mouse buttons

I3. **Per-button pass.** For every button number b from 0 to (button count - 1) in order: if b is pressed this frame, then (b = 0 only) the active text
    entry loses focus (I23) before anything else; then walk the root list from the front-most element to the back-most while the event is not consumed,
    asking each element's *over test* (I4): result 1 ("over or capturing") calls the element's down routine with the position relative to the element (mouse
    position minus the element's x and y, un-truncated floats) and the button number; a true result consumes the event and ends the walk; result 0 ("outside")
    calls the element's down-outside routine (I8) with the same position; result -1 ("ignore") does nothing. If b is released this frame the same walk is
    made with the up routines. Press and release of one button cannot occur in the same frame. After the pass, `consumedClick` is the result for b = 0 and `consumedRClick`
    for b = 1 (a debug gizmo test may also consume b = 0; ignore it). Elements behind a consuming element get neither the event nor an outside call; elements in
    front of it that were not hit get the outside call. Source: E; probe A_input_down_dispatch.
I4. **Over test of a root element** (`mouse position` in window pixels): returns -1 when (the tutorial holds control and the element does not ignore loss of control),
    or the element is invisible, or a modal dialog (I20) is set, visible and is a different element; otherwise returns 1 when the element is capturing (`setCapture(true)`),
    otherwise 1 when the point is in the element's rectangle using the rule of `element-tree.md` T30 (with the draw-height cap), otherwise 0. The order matters:
    capture is checked after visibility and modality, before the rectangle. Source: E; probe A_input_capture.
I5. **Element left-down routine** (measured edge cases, run s5-probes-20261108T050658Z-7998f0: a child at (20,20) in its parent with the pointer on its first pixel is **not** hit by the left press but is hit by the left release and by both right-button events; one pixel further in it is hit by the press; a root at (100,100) is hit at its first pixel by press and release; a click on nothing gives outside calls to every root and its children for press and release of both buttons) `onMouseDown(x, y)` (x, y relative to this element; for a child they are the parent's x, y minus the child's truncated scrolled (quirk Q203)
    position). In order: (1) if this element has been clicked before (the "clicked" mark is set), the rule I12 holds and the table has an own `onMouseDoubleClick`: clear
    the mark and run the double-click routine (I12) instead of everything below; (2) set the mark, remember x, y and the time in milliseconds; (3) return false when a draw-height
    cap refuses (T12b); (4) return false when the element is invisible; (5) if the table has `onFocus`, call `onFocus(table, x - xScroll, y - yScroll)` (the argument is
    shifted by this element's own scroll); (6) the children from last to first: a child that is not preceded by a consuming child and is hit (strict top-left rule, T31) or
    is capturing gets its down routine with (x - trunc(cx), y - trunc(cy)) where cx, cy are its scrolled position; if that returns true, remember "a child consumed". Every
    other child (outside, or after a consumer, **visible or not**) whose table has `onMouseDownOutside` gets the call `onMouseDownOutside(childTable, x - xScroll, y - yScroll)`
    with the **parent's** coordinates (shifted by the parent's scroll) and its own children are not visited (I8); (7) if the table exists: if a child consumed, call own
    `onMouseDownOutside(table, x - xScroll, y - yScroll)` if present and ignore the result; return true. Otherwise call own `onMouseDown(table, x - xScroll, y - yScroll)` if present and
    interpret the result by I9; (8) return "a child consumed" (false if no table, no handler, or the handler answered false). Source: E; probe A_input_down_dispatch.
I6. **Element left-up routine** `onMouseUp(x, y)`. (1) draw-height cap refusal as T12b; invisible returns false. (2) The children from last to first: a child not preceded by
    a consumer that is hit (inclusive top-left rule, T31) or capturing gets its up routine with (x - trunc(cx), y - trunc(cy)); a true result is remembered; every other child
    gets its up-outside routine (I8) with the same child-relative position. (3) If the table exists: if a child consumed, call own `onMouseUpOutside(table, x - xScroll, y - yScroll)`
    if present, ignore the result, return true; otherwise call own `onMouseUp(table, x - xScroll, y - yScroll)` if present and interpret by I9 with default
    "consumes mouse events" for nil. (4) return "a child consumed". Source: E; probe A_input_down_dispatch.
I7. **Right-button routines** `onRightMouseDown(x, y)` and `onRightMouseUp(x, y)` follow I5 and I6 with these differences: callbacks are `onRightMouseDown`, `onRightMouseUp`, `onRightMouseDownOutside`,
    `onRightMouseUpOutside`; the child hit test is inclusive at the top-left for both; there is no `onFocus` call and no clicked mark or double-click; the visibility check is first;
    and the default for a nil or non-boolean Lua result is **true** (always consumes), not the consumes-mouse-events flag. Source: E; probe A_input_down_dispatch.
I8. **Outside routines.** Down-outside: for a child not hit during a parent's down routine, the parent calls the child's table `onMouseDownOutside` directly (I5(6), parent-local
    coordinates, no recursion). For a root element that is "outside" (I3), the down-outside routine calls the element's own `onMouseDownOutside(table, x - xScroll, y - yScroll)`
    (coordinates relative to the element) and then recurses into every child (last to first) with (x - trunc(child x), y - trunc(child y)) (no scroll term for down-outside recursion,
    scroll term for up-outside recursion: x - trunc(child scrolled x)). Up-outside (and both right-button outside routines) always recurse into all children, visible or not, calling each
    child's callback with its own coordinates shifted by the child's scroll `(x - xScroll, y - yScroll)`. Buttons other than 0 and 1 have no outside routines. Source: E; probe A_input_outside.
I9. **Result of a boolean callback.** The engine reads a callback result as: `true` or `false` only if the function returned a boolean; if the function returned nil or any other
    value, or the call failed with an error, the result is "none". For left-down, left-up: none means "the element's consumes-mouse-events flag", true means consumed, false means not
    consumed (and the rest of the routine falls to the final return). For the right-button routines and the double-click routine: none or true means consumed. For mouse-move: the result
    is not read (void call). For mouse-wheel: only the boolean true counts as consumed (none counts as not consumed). Source: E; probe A_input_results.
I10. **Other buttons (2 and above).** A press of button b >= 2 anywhere fires the events `OnKeyStartPressed(10000 + b)` and `OnKeyPressed(10000 + b)` once, a hold fires
    `OnKeyKeepPressed(10000 + b)` every frame (not on the pressed or released frame), a release fires nothing. Independently of that, root routing calls each visible element's
    `onConsumeMouseButtonDown` for the button, which for button >= 2 calls the table's `onMouseButtonDown(table, button)` only if the element has want-extra-mouse-events on, the table has
    that callback, and no child of the element is under the mouse (`isMouseOver`); it never consumes. Measured (oracle run s1-probes-20261108T041734Z-fdcc77): the root routing never calls a child, so a child element never receives `onMouseButtonDown`; with the pointer over a child, not even its parent does. Source: E; probe A_input_extra_buttons.
I11. **Events after the UI.** After routing (not for consumed events): left pressed and not consumed fires `OnMouseDown(x, y)`, then `OnKeyStartPressed(10000)`, then `OnKeyPressed(10000)`;
    left pressed and consumed marks the button "UI blocked" so that game-side tests of the button through key queries (`isKeyDown(10000)`, bindings) report false until the button is released
    (and the same for right with 10001). Left released and not consumed fires `OnMouseUp(x, y)` (also when the press was in the UI). Left held fires `OnKeyKeepPressed(10000)` on **every held frame, even when the press itself was consumed by the UI** (measured, oracle run s1-probes-20261108T041734Z-fdcc77: 10 events in 10 held frames after a press that the main menu swallowed; the consumed flag only exists in the press and release frames). Right pressed and not consumed fires `OnRightMouseDown(x, y)` and, if a world object is picked, `OnObjectRightMouseButtonDown(object, x, y)`; right released and not consumed fires
    `OnRightMouseUp(x, y)` and `OnObjectRightMouseButtonUp`. Measured (world, run s4-probes-20261108T044532Z-b38ed1): an unconsumed left click gives `OnMouseDown`, `OnKeyStartPressed(10000)`, `OnKeyPressed(10000)`, one `OnKeyKeepPressed(10000)` per held frame, `OnMouseUp`; a click on a consuming panel gives no `OnMouseDown`/`OnMouseUp` but still the held-frame `OnKeyKeepPressed` events; a right click in the world gives `OnRightMouseDown`, `OnKeyKeepPressed(10001)` per held frame, `OnRightMouseUp` (nothing at all over a consuming panel). Right held (neither pressed nor released this frame): if any root element would answer 1 to the over test (I4), `consumedRClick` becomes true;
    when not consumed, `OnKeyKeepPressed(10001)` fires every frame. Separately, while the right button has been held for 0.15 s or more and is not UI blocked, **every frame** fires `OnKeyStartPressed(10001)` and
    `OnKeyPressed(10001)` unless consumed. (0.15 s is the delay for a right button used as a key; the source repeats the events every frame.) The world-side right-click call on the picked object and the
    attack-binding click events run in the same pass and are world rules (`not probed`). Source: E; probe A_input_world_events.
I12. **Double click.** Rule: two left presses on the same element count as a double click when, comparing positions truncated to integers, |dx| <= 5 and |dy| <= 5 (relative to the element),
     and the time between the two presses (the time at which the element's down routine last recorded the click) is <= 500 ms. These two constants are also reported by `UIManager.getDoubleClickDist()`
     (5.0) and `UIManager.getDoubleClickInterval()` (500.0) and `UIManager.isDoubleClick(x1, y1, x2, y2, clickTimeMs)` implements the test with the current time (true when |x2-x1| <= 5,
     |y2-y1| <= 5 and now - clickTimeMs <= 500). The element's table must have a field `onMouseDoubleClick`; measured (oracle run s1-probes-20261108T041734Z-fdcc77): a function defined in the element's Lua class (inherited through the metatable) counts as well as an own field (the earlier "own field only" reading was contradicted); `setOnMouseDoubleClick(target, f)` stores f as an own field. The first press sets the
     mark, so it is a normal press; the second press (when the rule holds) clears the mark, does **not** run `onMouseDown` for this element or any child, and runs the double-click routine: false if a
     draw-height cap refuses (compared against this element's y, not the local position) or the element is invisible; otherwise call `onMouseDoubleClick(table, x - xScroll, y - yScroll)` and return true whatever the
     result. A third press starts a new pair. Because the check is made before the children are visited, an ancestor with a double-click handler receives the second press of a pair that happened
     over its child instead of the child. The mark is per element and is not cleared by presses elsewhere. Source: E; probe A_input_double_click.
I13. **Capture.** `setCapture(true)` makes an element answer 1 to the root over test regardless of position (I4) and makes a parent treat it as hit for down/up/wheel/move even when outside
     (T31). Captures do not stop other elements in front of it (they are asked first). Move events are delivered to a capturing element as "inside" (I14). While capturing, it also counts for
     `UIManager.isModalVisible()` (a visible, really visible capturing element anywhere in the tree makes it true; this is how shipped modal dialogs block world input). Nothing releases the capture except
     Lua calling `setCapture(false)`. Source: E; probe A_input_capture.

### C. Movement and wheel

I14. **Move routing.** When the pointer position differs from the previous frame's: for every root element from front to back that is visible (and not under tutorial control loss): if the pointer is
     outside the element's plain rectangle (no draw-height cap; T30 form) and the element is not capturing, call its move-outside routine with (dx, dy) = the pointer's change since the last frame
     (so the pointer-outside element always gets a call, even behind a consuming element); otherwise, if no earlier element consumed the move, call its move routine with (dx, dy); a true result
     consumes (elements below get nothing). After the pass: if nothing consumed and the first player exists, the world object under the pointer is picked and `OnMouseMove(x, y, xScaled, yScaled)` is
     fired -- **every frame in which nothing consumed, including frames where the pointer did not move** (measured in a world, run s4-probes-20261108T044532Z-b38ed1: 10 events in 10 stationary frames, also while the pointer rests over a consuming panel, because only a frame with pointer movement can be consumed; arguments `(x, y, scaledX, scaledY)`; a capturing element behind a front element receives the move as an inside move while the front element not hit gets move-outside). The last pointer position is stored after the pass (`UIManager.getLastMouseX()` and `getLastMouseY()`).
     Source: E; probe A_input_move.
I15. **Element move routine** `onMouseMove(dx, dy)`: refuses (false) if the parent's cap is set and at or below this element's y, or the element's own cap is set and at or below the pointer's y minus
     the element's absolute y, or if invisible. Calls `onMouseMove(table, dx, dy)` if present (void). Then children last to first, visible ones only: a child whose absolute rectangle (plain, `>=`/`<`) does not
     contain the pointer and is not capturing gets its move-outside routine (which calls its own `onMouseMoveOutside(table, dx, dy)` and recurses into its visible children); any other child, if nothing consumed yet
     (a capturing child is called even after a consumer), gets its move routine, and a true result marks consumed. The routine returns false only when nothing was consumed **and** the element's
     consumes-mouse-events flag is off; otherwise true. The move-outside routine of an element: call `onMouseMoveOutside(table, dx, dy)` if present then recurse into visible children. Source: E; probe A_input_move.
I16. **Wheel.** If the wheel value of the frame is not zero: `del` = +1 when the wheel value is negative (scrolled down) and -1 when positive (scrolled up). Walk the root list front to back; for each element for
     which `isPointOver(mouse)` is true (T32, including the occlusion test) or which is capturing, call its wheel routine; a true result stops the walk. The wheel routine of an element: false if (tutorial holds
     control and the element does not ignore it) or invisible; otherwise ask its visible children last to first (those whose absolute rectangle holds the pointer, or capturing) via the same routine; if a child
     answers true the element answers its consumes-mouse-events flag at once, without calling its own callback (so a child consumption through a non-consuming parent reports false and the root walk continues); otherwise call `onMouseWheel(table, del)` and answer true only
     when the Lua result is the boolean true. Whatever happened, the event `OnMouseWheel(wheelValue)` fires; if no element consumed, the world view zoom of the first player is asked to step by `del` (the zoom rules are the camera spec's). Source: E; probe A_input_wheel.
I17. **Mouse over.** `element:isMouseOver()` is `isPointOver` at the current pointer (T32). `UIManager.isForceCursorVisible()` is true when any visible root element has force-cursor-visible on or is under the pointer
     (`isMouseOver`); the world code uses it to keep the pointer visible while aiming (`windows-and-widgets.md` W6). Source: E; probe A_input_mouseover.

### D. Keyboard events

I18. **Key states.** Keys 1 to (key count - 1) are sampled each frame. A key is *down* if its state is set, *pressed* if down now and not at the previous sample, *released* if not down now and was. With a
     text box in text-entry mode all queries by key code below 10000 report false (measured, run s4-probes-20261108T044532Z-b38ed1: `isKeyDown(J)` is false while the raw key state is down). The engine keeps a per-key "eaten" mark that swallows the next release event of that key and is cleared by it
     (`GameKeyboard.eatKeyPress(code)` sets it; the text box sets it for Escape). Source: E; probe A_input_keyboard_events.
I19. **Key events to Lua.** In order, per key per frame, only on the main Lua thread and not while the load screen forbids events and not while a text box is in text-entry mode, and with the UI hooks of I21 asked first: (quirk Q206)
     - *released* (unless eaten, which swallows it): if no hook consumed the release, fire `OnKeyPressed(code)` (the event named OnKeyPressed fires on **release** for keyboard keys; see I10 for mouse buttons),
       then `OnCustomUIKey(code)` and `OnCustomUIKeyReleased(code)`. `OnKeyPressed` is skipped when the "do Lua key pressed" switch is off (`doKeyPress(false)`).
     - *held* (down at both samples): if no hook consumed, fire `OnKeyKeepPressed(code)` every frame (this is not the host's repeat rate), skipped when the switch is off.
     - *pressed*: if not eaten and no hook consumed, fire `OnKeyStartPressed(code)` (skipped when the switch is off) then `OnCustomUIKeyPressed(code)`.
     Source: E; probe A_input_keyboard_events.
I20. **Modal flag of the engine.** The engine has a single slot `UIManager.setModal(dialog)`/`getModal()` for the old Java modal dialog class; no shipped Lua sets it. When set, visible, and different from
     the asked element it makes the over test return -1 (I4) and hides the paused label. The shipped Lua instead blocks input by capture (I13) and by always-on-top. Source: E; probe A_input_capture (reads `getModal() == nil`).
I21. **UI key hooks.** Before firing the events of I19, the engine asks the root list front to back: for each visible root element with want-key-events on, the hook is `onKeyPress(table, code)`
     / `onKeyRepeat(table, code)` / `onKeyRelease(table, code)` (void call), followed by `isKeyConsumed(table, code)`; if that returns the boolean true, the key event is consumed: no Lua event for it is
     fired and the walk stops. Children of root elements are not visited (only root elements receive these hooks). Elements with want-key-events off are skipped. Source: E; probe A_input_wantkeyevents.
I22. **Key queries.** `isKeyDown(code)`: for code >= 10000 the mouse button state with the UI-blocked rule (a button that went down over the UI reports false until released; the right button reports true only
     after it has been held for 0.15 s); otherwise the sampled state, false during text entry. `wasKeyDown(code)` is the same for the previous sample. `isKeyPressed(code)` = down now and not before.
     The name forms `isKeyDown("Name")` / `isKeyPressed("Name")` / `wasKeyDown("Name")` resolve a key binding (I26). `isShiftKeyDown()` is left or right Shift (42, 54) via `isKeyDown(code)`; `isCtrlKeyDown()` 29 or 157; `isAltKeyDown()` 56 or 184;
     all false during text entry. `getKeyName(code)` returns the localized name for codes and `"Mouse button N"`-style translated text for >= 10000; `getKeyCode(name)` is the inverse for host key names.
     Source: E; probe A_input_keybindings.

### E. Text entry

I23. **Focus.** At most one text box is *the active text entry* (global). A text box becomes active when it is clicked while it is editable or selectable (down routine, I24), or when Lua calls its `focus()`; the
     previously active box leaves text-entry mode (its `onLostFocus` is called, its frame goes back to the standard colour). Any left-button press anywhere (before routing) ends text entry of the active
     box unless its UI name contains `chat text entry`. `unfocus()` ends it explicitly and calls `onLostFocus(table)`. A box constructed becomes the global active-entry pointer immediately but is not in text-entry
     mode (typing goes nowhere) until it is clicked or focused. There is no other keyboard focus in the engine, no focus order and no Tab navigation: Tab reaches only a text box in text-entry mode (I24). Source: E; probe A_input_textentry.
I24. **Text box click.** `UITextBox2` down routine: invisible returns false; a child under the pointer (other than its frame) takes the click; the clear button (when enabled and the text is not empty, the rightmost 4 + clear button size pixels
     inside the inset) clears the text and consumes; if the box is neither editable nor selectable the click is not consumed and text entry is off; otherwise the box becomes active, sets the cursor to the pixel position and starts a selection range;
     returns true. This down routine replaces the generic one completely: the table's `onMouseDown`, `onFocus`, the double-click handling and the children walk of I5 are not run; the up routine does run the
     generic one (so the table's `onMouseUp` is called) and always answers true. Moving with the left button held extends the selection; releasing ends it. Source: E; probe A_input_textentry.
I25. **Key queue during text entry.** In the frame step after drawing, while the active box is editable and in text-entry mode, all queued key events (presses and the host's key repeats, repeat events are enabled by
     the first text box ever made) are consumed by the box and **not** by the normal key events (I19 suppresses them during entry). For each key press event: Enter (28, numpad 156): `onKeyEnter` (multi-line box: inserts a line break if the line count is below its maximum
     lines, else nothing; single-line: Lua callback `onCommandEntered(table)`); Escape (1): `onOtherKey(table, 1)` and the key release is eaten (I18); Tab (15): `onOtherKey(table, 15)` and the Lua event `SwitchChatStream`; Caps Lock (58), Ctrl (29, 157), Shift (42, 54),
     Alt (56, 184) and the function keys (59 to 68, 87 to 105, 113): ignored; Home 199, End 207, Up 200, Down 208, Left 203, Right 205, Delete 211, Backspace 14: cursor and delete edits; Ctrl+V (47), Ctrl+C (46), Ctrl+X (45), Ctrl+A (30)
     with a Ctrl key held: paste, copy, cut, select all; any other key: if the "ignore first" flag is not set and the text is shorter than the box's maximum length, the typed character from the host (if it is non-zero) is inserted,
     after the filters (numbers only: only digits, `.` and `-`; letters only: only ASCII letters). The "ignore first" flag set by `ignoreFirstInput()` stays on for the rest of that frame's queue and is then cleared. Source: E; probe A_input_textentry.
I26. **Text editing semantics (`UITextBox2`).** Text positions are character offsets into the unmasked text. Insert replaces a selection or inserts at the cursor; the cursor and the selection anchor then sit after the new
     character; Backspace deletes the selection or the character before the cursor; Delete deletes the selection or the character after; each edit that changes text calls `onTextChange(table)` (measured: at that moment `getText()` still returns the text before the edit; it catches up at the next update, which is also when `setMaxTextLength` truncates, so typing a 4th character into a limit-3 box still calls `onTextChange` a 4th time); cut and paste follow the same rule
     (cut does not call `onTextChange`; paste does); Up and Down call `onPressUp(table)` / `onPressDown(table)` after moving the cursor between lines; Left and Right move one character and clamp, the anchor follows unless a Shift key is down
     (Home and End the same, Home/End are per display line). Defaults: maximum length 2000 characters, the separate Lua-set `setMaxTextLength(n)` (default -1 = off) truncates the text at every update, `setForceUpperCase(true)` upper-cases at every
     update; `setMasked(true)` shows `*` per character (the unmasked text is kept); `setMaxLines(n)` default 1 and `setMultipleLine(true)`; lines are wrapped at spaces to the width minus twice the inset minus 17 pixels (inset 2, or 5 with a frame).
     The caret blinks 12 ticks on and 8 ticks off, ticks counted at 30 per second of real time, advanced once per frame. Colours: standard frame (50, 50, 50, 212), active frame (50, 50, 127, 212), caret (170, 170, 220, 240),
     selection (100, 100, 220, 160) (RGBA 0 to 255). Source: E; probe A_input_textentry (behaviour only; colours via `P.shot` in a later pass).
I27. **Text box Lua callbacks (all optional, protected calls, table first):** `onCommandEntered`, `onTextChange`, `onPressUp`, `onPressDown`, `onOtherKey(key)`, `onLostFocus`. The text box's own update (frame update; it does not call the generic element (quirk Q204)
     update, so the table's `update` callback and its children's updates are **not** run for a text box; its render does call the generic render, so `prerender`/`render` run). Source: E; probe A_input_textentry.

### F. Key bindings

I28. **The table.** The engine keeps a map from binding name (a string; the 83 base names are the ids of `KeybindId`, for example `"Forward"`, `"Attack/Click"`, `"Toggle Inventory"`; mods add more with `KeybindId.register`) to a binding of: primary
     key code, alternate key code, requires-Shift, requires-Ctrl, requires-Alt. `getCore():addKeyBinding(name, key, altKey, shift, ctrl, alt)` stores it, replacing any previous binding of that name; the name `KeybindId` objects are accepted in place
     of strings. `getCore():reinitKeyMaps()` empties the table. `getCore():getKey(name)` and `getAltKey(name)` return the primary and alternate codes, 0 for a name that is not in the table; `getCore():getKeyBinding(name)` returns an "empty" binding (name `empty`, codes 0, no modifiers)
     for a missing name; a lookup by key code returns the first binding stored for that primary key code (the alternate code is not indexed) or the empty binding. `getCore():isKey(name, code)` is true when the binding is valid (I29) and either code equals `code`.
     Source: E; probe A_input_keybindings.
I29. **Valid binding test** (used by the name forms of the key queries): a binding is *invalid* (never reported down) when both codes are 0. Otherwise: if its alternate code is a mouse button (>= 10000) that is down by the UI-checked state, or its primary code is one, it is valid. If its primary code is a
     Shift key (42 or 54) it is valid only while a Shift key is down; likewise a Ctrl key (29, 157) needs Ctrl, an Alt key (56, 184) needs Alt. For any other primary code: invalid when it requires Shift and neither Shift key is down, likewise Ctrl and Alt; then, among the
     other bindings with the same primary code whose modifier set differs from this one: if this binding's modifier set does not equal the currently held set while some other one's does, this one is invalid. Otherwise valid (so a plain binding stays valid while Shift is held unless a Shift variant exists). The held modifier keys are read from the raw key states, which are **not** blanked during text entry.
     Source: E; probe A_input_keybindings (only the no-modifier cases; modifier cases need `P.keydown`).
I30. **Key file.** The file is written and read by shipped Lua through the cache file calls, not by the engine: `keysB42.ini` in the Lua cache folder (`Zomboid/Lua/`), one `Name=key:N[;altCode:N][;shift:true][;ctrl:true][;alt:true]` line per binding after a `VERSION=` line and `[Section]` label
     lines, CRLF line ends, UTF-8; the old `keys.ini` is read when `keysB42.ini` does not exist (lines `Name=key/alt`, version below 2). The defaults come from the shipped `keyBinding.lua`. Reading builds the table with `addKeyBinding` after `reinitKeyMaps`; saving
     calls `addKeyBinding` for every row again. The engine's only part is the file calls (`getFileReader`, `getFileWriter`, `cacheFileExists`; `spec/lua-api/`) and the table of I28. Source: shipped Lua call sites (class A) and E for the calls.

### G. Players and splitscreen

I31. **One pointer, one keyboard.** The mouse and keyboard belong to the first local player (player index 0). Mouse events carry no player index. The root list is shared by all local players. Window space per local player: with more than one player, each gets half the width
     (players 1 and 3 start at half the width) and, with more than two players, half the height (players 2 and 3 start at half the height); with one player the whole window. These rectangles are what `getPlayerScreenLeft(i)`, `getPlayerScreenTop(i)`,
     `getPlayerScreenWidth(i)` and `getPlayerScreenHeight(i)` return (the shipped Lua uses them to place per-player UI and to keep windows inside a player's area; the engine does not clamp). Source: E; probe A_input_players.

## Key code table

The values of the Lua-visible constants of class `Keyboard` named `KEY_` plus the key name (for example `Keyboard.KEY_J`; the LWJGL 2 scan code set; `Keyboard.KEYBOARD_SIZE` is 256, `Keyboard.CHAR_NONE` is 0). Source: read from the game's keyboard constant class (class E); three of them (`KEY_LWIN` 219, `KEYBOARD_SIZE` 256, `CHAR_NONE` 0) also appear as `constant` rows in the generated Lua surface list, and the probe `A_input_keybindings` emits a selection from the running game to confirm. `KEY_LMETA` equals `KEY_LWIN` (219) and `KEY_RMETA` equals `KEY_RWIN` (220). Format: name code.

NONE 0; ESCAPE 1; 1 2; 2 3; 3 4; 4 5; 5 6; 6 7; 7 8; 8 9; 9 10; 0 11; MINUS 12; EQUALS 13; BACK 14; TAB 15; Q 16; W 17; E 18; R 19; T 20; Y 21; U 22; I 23; O 24; P 25; LBRACKET 26; RBRACKET 27; RETURN 28; LCONTROL 29; A 30; S 31; D 32; F 33; G 34; H 35; J 36; K 37; L 38; SEMICOLON 39; APOSTROPHE 40; GRAVE 41; LSHIFT 42; BACKSLASH 43; Z 44; X 45; C 46; V 47; B 48; N 49; M 50; COMMA 51; PERIOD 52; SLASH 53; RSHIFT 54; MULTIPLY 55; LMENU 56; SPACE 57; CAPITAL 58; F1 59; F2 60; F3 61; F4 62; F5 63; F6 64; F7 65; F8 66; F9 67; F10 68; NUMLOCK 69; SCROLL 70; NUMPAD7 71; NUMPAD8 72; NUMPAD9 73; SUBTRACT 74; NUMPAD4 75; NUMPAD5 76; NUMPAD6 77; ADD 78; NUMPAD1 79; NUMPAD2 80; NUMPAD3 81; NUMPAD0 82; DECIMAL 83; F11 87; F12 88; F13 100; F14 101; F15 102; F16 103; F17 104; F18 105; KANA 112; F19 113; CONVERT 121; NOCONVERT 123; YEN 125; NUMPADEQUALS 141; CIRCUMFLEX 144; AT 145; COLON 146; UNDERLINE 147; KANJI 148; STOP 149; AX 150; UNLABELED 151; NUMPADENTER 156; RCONTROL 157; SECTION 167; NUMPADCOMMA 179; DIVIDE 181; SYSRQ 183; RMENU 184; FUNCTION 196; PAUSE 197; HOME 199; UP 200; PRIOR 201; LEFT 203; RIGHT 205; END 207; DOWN 208; NEXT 209; INSERT 210; DELETE 211; CLEAR 218; LMETA 219; LWIN 219; RMETA 220; RWIN 220; APPS 221; POWER 222; SLEEP 223.

### H. Key names (found by the call census)

I32. **Key names.** `Keyboard.initKeyNames()` (called when the options screen is built, and once when the host window is created) rebuilds two tables from the constants of the `Keyboard` class: key code to name and name to key code. Every constant `KEY_<name>` of the key code table at the end of this spec whose name does not end in `WIN` contributes the name `<name>`, except: the ten numeric keypad digit keys and the keypad separator/operator keys get the name `KP_<n>` form (`NUMPAD` replaced by `KP_`; `KP_` plus the rest for the operator keys); and for every other key that has a host scan code, the name is replaced by the host layout's printable name for that key, upper-cased (so letter keys carry the letter of the active keyboard layout and punctuation keys their symbol). `getKeyName(code)` (global, `Input` semantics) returns, for codes >= 10000, the translated text of `IGUI_mouse_btn_<n>` (for example 10000 gives `Left Click`, measured in run s1-probes-20261108T041734Z-fdcc77), otherwise the translation of `IGUI_Key_<name>` if that text exists, else the name; `Keyboard.getKeyName(code)` returns the raw table name (nil for an unnamed code); `getKeyCode(name)` returns the code for a name, with the special names `Left SHIFT` (42), `Right SHIFT` (54), `Left ALT` (56), `Right ALT` (184) accepted, and 0 for an unknown name. Measured (run s5-probes-20261108T050658Z-7998f0, US layout): `Keyboard.getKeyName` gives `ESCAPE`, `BACK`, `TAB`, `RETURN`, `LCONTROL`, `A`, `LSHIFT`, `SPACE`, `F1`, `KP_7`, `KP_ENTER`, `HOME`, `UP`, `DELETE`, `LMETA` (219, never `LWIN`), `NONE` (0) and nil for 255 and for mouse codes; the global `getKeyName` returns the translated `Left Control`, `Left Shift`, `Left Alt`, `Space`, `Left Command` for those with a translation, `Left Click`, `Right Click`, `Mouse Btn 2` for 10000 to 10002, and `nil` for 255; `getKeyCode` gives `ESCAPE` 1, `W` 17, `Left SHIFT` 42, `Right ALT` 184, unknown 0. Because the host layout enters, key names are **layout dependent**: the oracle's US layout gives `W` for code 17. Source: E; probe A_input_keynames.

## Oracle results (runs s1-probes-20261108T041734Z-fdcc77, s4-probes-20261108T044532Z-b38ed1, s5-probes-20261108T050658Z-7998f0, s6-probes-20261108T051831Z-a65a3e; checker `tests/oracle/ui/check_A.py`)

Verdicts: **verified** = every observable claim agreed, **partly** = what was measured agreed and the missing corner is named, **source-only** = not observed (reason given). Where an earlier statement was contradicted, the rule text above is the corrected one and the verdict is for the corrected rule. Measured numbers are those of the latest run named in the row.

| ledger id | verdict | measured / reason |
|---|---|---|
| ui.input.frame.001 | partly | key events arrive in the keyboard step each frame (see I19) |
| ui.input.mouse.001 | partly | host pointer (x, y) requested at window pixel -> getMouseX() = x, getMouseY() = the requested row minus the harness offset (0 in this run; the game's own row is the host row minus one, so a request for row 719 reads 718 at the bottom edge where the host row cannot exceed 719); getMouseXScaled/YScaled equal the plain getters at zoom 1; rows [(10, 20, 10, 20), (333, 444, 333, 444), (1279, 719, 1279, 718)] / not observed: right and bottom edge behaviour, (0,0) request (the pointer did not move there) |
| ui.input.mouse.002 | verified | P.wheel(1) -> OnMouseWheel(1), P.wheel(-1) -> OnMouseWheel(-1): one notch = +-1 |
| ui.input.route.001 | verified | front elements not hit get MouseDownOutside first, the hit element handles it, elements behind a consumer get nothing; clicking raises the clicked root (onFocus) so list order changes |
| ui.input.route.002 | partly | a capturing element behind answers 'over' for a press far outside (CAP.onMouseDown(200,400)) / not observed: modal slot -1, invisible -1 |
| ui.input.down.001 | verified | press in a grandchild: C2 (not hit) gets parent-local (35,35), G's press handler at (5,5), then the consumed-child outside calls C1(15,15), R1(35,35); press in a child only: non-hit G gets (80,80) in C1 coordinates |
| ui.input.up.001 | verified | release: non-hit children get up-outside in their OWN coordinates (C2 -115,-115; G 70,70), hit child gets MouseUp, then the consumed-child outside calls |
| ui.input.right.001 | partly | right routines mirror the left ones (same coordinates); a nil result consumes right presses even when the element does not consume mouse events (left presses pass through) / not observed: no onFocus call / no double click for right |
| ui.input.outside.001 | verified | down-outside from a parent: parent-local, shifted by the parent's scroll, no recursion; root-level down-outside recurses with child coordinates and NO scroll term; up-outside recurses with child coordinates including the scroll term (170 vs 150) |
| ui.input.result.001 | partly | true consumes, false never consumes (left and right), nil/number/string: left follows the consume flag, right always consumes / not observed: wheel result reading (the back element is occluded) |
| ui.input.extra.001 | verified | middle press: OnKeyStartPressed+OnKeyPressed once, OnKeyKeepPressed while held; onMouseButtonDown(2) only on the root element under the pointer when no child is under it (a child element never gets it) |
| ui.input.world.001 | partly | unconsumed left click: OnMouseDown, OnKeyStartPressed(10000), OnKeyPressed(10000), OnKeyKeepPressed every held frame (3), OnMouseUp; a press on a consuming panel gives no OnMouseDown/OnMouseUp/OnKeyStartPressed but still 3 OnKeyKeepPressed events / not observed: right button 0.15 s delay events (P.mousedown(3) produced no events) |
| ui.input.world.002 | partly | right click in the world: OnRightMouseDown, OnKeyKeepPressed(10001) each held frame (4), OnRightMouseUp; over a consuming panel nothing at all (not even KeepPressed) / not observed: the 0.15 s key delay events (P.mousedown(3) does not press the right button), OnObjectRightMouseButtonDown |
| ui.input.dblclick.001 | verified | double at 500 ms, none at 566 ms (limit 500); double at dx=5, none at dx=6; a handler defined in the Lua class (inherited) counts (the pre-run rule said own field only; corrected); second press of a pair goes to the ancestor's handler |
| ui.input.capture.001 | verified | isModalVisible false/true/false with capture off/on/hidden; a capturing element receives the move as 'inside' (CAP.onMouseMove, delta (10,20)) while the front element not hit gets move-outside; a consuming front element is asked first and keeps the click from a capturing element behind; a capturing element gets presses (and releases) anywhere with its own coordinates |
| ui.input.move.001 | verified | deltas = new - old pointer; outside elements get move-outside even behind a consumer; a consuming element hides an overlapped element completely; no move call for a stationary pointer; in a world OnMouseMove fires on every frame (10 in 10 stationary frames, also over a consuming panel because a stationary pointer never counts as consumed) with arguments (x, y, scaledX, scaledY), e.g. 700,400,700,400 |
| ui.input.move.002 | verified | parent's own move first, then children; non-hit visible children get move-outside; invisible children are skipped; a non-consuming element does not stop the walk |
| ui.input.wheel.001 | partly | wheel value +1 -> del -1 (and -1 -> +1); topmost element under the pointer only (an occluded back element is never asked); a consuming child stops the walk before its parent's callback; OnMouseWheel always fires / not observed: unconsumed wheel stepping the zoom, parent consume flag changing the answer |
| ui.input.over.001 | source-only | isForceCursorVisible() is already true at every pointer position in the menu (some menu element is always under it); rerun in world / s5: isForceCursorVisible is true at every pointer position in menu and world (some always-present element is under the pointer); not isolable from Lua |
| ui.input.key.001 | verified | eaten key swallows its next release; isKeyDown/isKeyPressed edges as sampled; while a text box is in text-entry mode isKeyDown(J) is false although the raw key state is down |
| ui.input.key.002 | verified | press: OnKeyStartPressed, OnCustomUIKeyPressed; each held frame OnKeyKeepPressed (7); release: OnKeyPressed, OnCustomUIKey, OnCustomUIKeyReleased; an eaten key swallows the whole release; doKeyPress(false) silences only the three On(Key...) events |
| ui.input.modal.001 | partly | getModal() is nil in the stock client; the blocking effect of a set modal slot is not observable from Lua without ModalDialog |
| ui.input.keyhook.001 | verified | front element's hooks first; isKeyConsumed(true) stops the walk and suppresses the Lua event; hidden, no-want and child elements get nothing |
| ui.input.keyquery.001 | partly | name forms resolve bindings (I29 results); getKeyName(10000)='Left Click', getKeyName(W)='W'; mouse-code UI-blocked rule and text-entry blanking not probed |
| ui.input.text.001 | partly | click focuses; the previously active box (also an unfocused newest box) gets onLostFocus; any left press unfocuses the active box / not observed: chat-entry exception |
| ui.input.text.002 | partly | click focuses an editable box (measured); clear button, selectable-only box, drag selection not probed |
| ui.input.text.003 | partly | typed characters never produce OnKeyStartPressed/OnKeyPressed; Enter -> onCommandEntered, Tab -> onOtherKey(15), Escape -> onOtherKey(1) (and its release is eaten: no OnKeyPressed); digits/./- only filter keeps '1-.2'; letters only keeps 'aB'; Ctrl+A then a key replaces everything / not observed: SwitchChatStream event, ignore-first flag, clipboard keys |
| ui.input.text.004 | partly | insert/backspace/left-arrow/cursor positions; setMaxTextLength(3): the 4th character IS typed (4 onTextChange calls) and cut at the next update to '123'; getText() lags one update behind the callback; force upper case / not observed: mask, multi-line, wrapping width, caret blink, colours |
| ui.input.text.005 | partly | onTextChange/onCommandEntered/onOtherKey/onLostFocus called as specified; getText() inside onTextChange shows the text before the edit; update-skips-table-update not probed |
| ui.input.bind.001 | partly | unknown name -> 0/0, isKey, re-add replaces (key 50, alt 49); 83 stock bindings read, Forward=17/0, Attack/Click=10000/0 / not observed: lookup by key code index |
| ui.input.bind.002 | partly | J alone: plain valid, shift variant invalid; J+Shift: only the shift variant valid (the more specific wins); the alternate code works / not observed: modifier keys as primary codes, ctrl/alt, mouse codes |
| ui.input.bind.003 | partly | Lua-owned key file |
| ui.input.player.001 | partly | one local player: left 0/640/0/640, top 0/0/360/360, full width and height (index only moves the origin) / not observed: rectangles with 2, 3 and 4 players |
| ui.input.keycodes.001 | partly | 29 sampled key constants equal the table / not observed: the other 104 names |
| ui.input.keynames.001 | partly | getKeyCode('ESCAPE')=1, 'Left SHIFT'=42, 'Right ALT'=184, unknown=0; getKeyName(10000)='Left Click'; names row: ['1:ESCAPE / ESCAPE', '14:BACK / BACK', '15:TAB / TAB', '28:RETURN / RETURN', '29:LCONTROL / Left Control', '30:A / A'] / not observed: host-layout dependence (one layout only) |

## Names found by the call census (input-device names)

Source: `spec/ui/call-census.md` (1,601 engine names the shipped UI Lua calls) minus the names already in the spec/ui files (`.local/ui-work/missing-names.tsv`). Columns: receiver class (or `(global)`), the names, how many of the 43 census screens call them (min-max), and where the behaviour is. `sim API` means a simulation getter or setter that the UI only reads or calls; its behaviour belongs to the simulation spec named.

| class | names | screens | covered by |
|---|---|---|---|
| IsoPlayer | getJoypadBind, isIgnoreContextKey | 3-11 | J21 |
| WorldMapStreetsV1 | setMouseOverStreet | 6-6 | world map API (map spec); pointer-over street set by the map element |
| CharacterJoypadAxis2dBinding | findBindings | 1-1 | J20 |
| CharacterJoypadButtonBinding | findBindings | 1-1 | J20 |
| CharacterJoypadButtonBinding | getAxisMinThreshold, isAxisMaxThresholdInfinity | 1-1 | J20 |
| Keyboard | initKeyNames | 1-1 | I32 |

## Quirks

Q-in-1 (I5(6)) parent-local coordinates for children's outside call. Q-in-2 (T31) strict top-left on press. Q-in-3 (I11) `OnMouseMove` every frame, and right-button key events every frame after 0.15 s. Q-in-4 (I19) `OnKeyPressed` at key release. Q-in-5 (I21) hooks reach
only root elements. Q-in-6 (I12) a handler in the class counts as a double-click handler too (measured). Q-in-7 (I27) text box update does not run the table's update. Each is copied as is; registry rows are to be added when the code is tagged.

## Ranges and edge cases

- Button count is the host mouse's button count (at least 3 expected); loops use it.
- Pointer outside the window: the last sampled position is used; no special case.
- Several events in one frame: press and release of different buttons are handled independently in button order; a left press and a right press in one frame both route.
- An element removed from its parent or hidden by a callback during routing: the child list loops re-read the list size where the source does (up), otherwise the loop may skip or repeat; unspecified.
- Key code 0 never produces events (loop starts at 1).
- Text entry while paused is the same (the UI update runs when paused).

## Randomness

None.

## Lua-visible API

Globals: `getMouseX`, `getMouseY`, `getMouseXScaled`, `getMouseYScaled`, `setMouseXY`, `isMouseButtonDown`, `isMouseButtonPressed`, `isKeyDown` (int, string, `KeybindId`), `wasKeyDown`, `isKeyPressed`, `isShiftKeyDown`, `isCtrlKeyDown`, `isAltKeyDown`, `isMetaKeyDown`,
`getKeyName`, `getKeyCode`, `doKeyPress`, `queueKeyEvent`, `queueCharEvent`, `getPlayerScreenLeft`, `getPlayerScreenTop`, `getPlayerScreenWidth`, `getPlayerScreenHeight`, `getFileReader`, `getFileWriter`, `cacheFileExists`.
Classes: `Mouse` (static `getXA`, `getYA`, `getX`, `getY`, `isLeftDown`, `isLeftPressed`, `isLeftReleased`, `isRightDown`, `isRightPressed`, `isRightReleased`, `isMiddleDown`, `isButtonDown`, `isButtonPressed`, `isButtonReleased`, `wasButtonDown`, `isRightDelay`, `UIBlockButtonDown`, `setXY`,
`setCursorVisible`, `isCursorVisible`, `getWheelState`, constants `LMB`, `RMB`, `MMB`, `BTN_OFFSET`), `GameKeyboard` (static `isKeyDown`, `wasKeyDown`, `isKeyPressed`, `whichKeyDown`, `whichKeyPressed`, `whichKeyWasDown`, `whichKeyDownIgnoreMouse`, `eatKeyPress`, `setDoLuaKeyPressed`),
`Keyboard` (key constants `KEY_*`), `KeybindId` (`get`, `register`, `getId`, 83 static ids), `Core` (`addKeyBinding`, `reinitKeyMaps`, `getKey`, `getAltKey`, `getKeyBinding`, `isKey`), `UIManager` (`getLastMouseX`, `getLastMouseY`, `isDoubleClick`, `getDoubleClickInterval`, `getDoubleClickDist`, `getPicked`, `getPickedTile`, `getPickedTileLocal`, `getTileFromMouse`, `isForceCursorVisible`, `isModalVisible`, `getModal`, `setModal`),
`UITextBox2` (`new`, `focus`, `unfocus`, `isFocused`, `SetText`, `getText`, `getInternalText`, `setEditable`, `isEditable`, `setSelectable`, `setMasked`, `setMultipleLine`, `setMaxLines`, `setMaxTextLength`, `setForceUpperCase`, `setOnlyNumbers`, `setOnlyText`, `setClearButton`, `setPlaceholderText`, `setCursorPos`, `getCursorPos`, `selectAll`, `ignoreFirstInput`, `setTextRGBA`, `setFont`, `setHasFrame`, `setWrapLines`, `setCentreVertically`).
Events: `OnMouseDown`, `OnMouseUp`, `OnMouseMove`, `OnRightMouseDown`, `OnRightMouseUp`, `OnMouseWheel`, `OnKeyStartPressed`, `OnKeyPressed`, `OnKeyKeepPressed`, `OnCustomUIKey`, `OnCustomUIKeyPressed`, `OnCustomUIKeyReleased`, `OnObjectLeftMouseButtonDown`, `OnObjectLeftMouseButtonUp`,
`OnObjectRightMouseButtonDown`, `OnObjectRightMouseButtonUp`, `OnContextKey`, `SwitchChatStream`, `OnResolutionChange`.

## Harness

Harness name `ui_input`. Scenario family: probes `A_input_*.lua` (stock client, real pointer and keyboard injected by the runner), compared field by field against the Rust engine's replay with the same injected input trace.

## Examined / not examined

Examined (source): root routing, element routines for left/right/other buttons, double click, capture, move and wheel routing, keyboard sample to events, UI key hooks, the text box, the key binding table and the key file reader/writer from the shipped Lua's call side.
Not examined: the world side of mouse input (picking, `onMouseLeftClick`, `onMouseRightClick`, drag objects, the attack-binding click events), the player input component (movement keys, aiming), voice/chat key handling, `AtomUI` elements and `UI3DScene`'s own input, the chat window's text entry specialities
(`chat text entry` UI name beyond I23), the host layer (how the host reports presses, repeat rate and delay, wheel units, pointer lock), `Mouse.next`/`Keyboard.next` queue semantics, gizmo hit test, debug console input, the Lua debugger key loop, the per-player `CharacterInputComponent`.

Source-only after oracle run s1-probes-20261108T041734Z-fdcc77, with the reason: I2 pointer y flip and edge values (the probe's calibration moved the pointer to unexpected places; calibration removed, retest in `A_input_mouse_state`), I11 (the main menu swallows every click in `context: menu`, so `A_input_world_events` now runs in `context: world`; the right-button rows need that run), I14 `OnMouseMove` (the menu has no first player: `A_input_move_world`), I17 force-cursor (already true in the menu: `A_input_move_world`), I13 move events to a capturing element (probe bug fixed), I22 text-entry blanking (`A_input_text_gating`), I3 root-level up-outside and nowhere clicks (blocker panel added), I20 modal slot blocking, I24 clear button and selection, I25 SwitchChatStream and ignore-first, I26 mask/multi-line/wrap/blink, I31 more than one player, I30 (Lua-owned).

Final counts after oracle run s6-probes-20261108T051831Z-a65a3e (this spec's ledger rows): 13 verified, 21 partly measured, 1 source-only. Source-only rows are those the oracle host cannot reach (controllers, world tooltip objects, tutorial and follow-game-world elements, the captured pointer mode, engine-error paths, pixel cull constants, the inventory drag with a collapsed page) or that no probe observes yet; each row's reason is in the table above.
