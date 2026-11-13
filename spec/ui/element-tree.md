# UI element tree: elements, parenting, order, scrolling, clipping, callbacks

Ledger ids: ui.tree.* (see `.local/ui-work/ledger-A.tsv` until merged)          Tier: exact (state and order), free (pixels)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/element-tree.md"
Status: the rules were read from the game's source; the first oracle run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_A.py`) confirmed the ones marked in "Oracle results" below, contradicted two statements (T3 exception, T17(3), both corrected in place) and left the rest source-only with the reason given there.

## Behaviour

The engine owns a list of top-level UI elements (the root list), back to front. Every on-screen widget of the shipped Lua (panels,
buttons, windows, lists, text boxes, menus) is one engine element, created from Lua, linked to the Lua table that created it, and
placed either in the root list or as a child of another element. The engine does four jobs for this tree and nothing more: it keeps the
membership and order (which element is in front), it computes absolute positions (position plus parent chain plus scroll), it runs
the per-frame update and render passes and calls Lua callbacks on each element's table at fixed points, and it routes mouse and key
input to elements (that part is `spec/ui/input.md`). Everything else (layout, docking, scroll bars, clipping of scrolled content,
dragging windows, styles, text) is shipped Lua running on top of these primitives.

Terms. An *element* is an engine UI object of the class Lua sees as `UIElement` (also the text box `UITextBox2`, the radial menu
`RadialMenu`, the tooltip `ObjectTooltip`, and other engine-made widgets, which are elements with extra behaviour). The element's *table* is
the Lua table it was created for. *Root list* is the engine's list of top-level elements, reached from Lua as `UIManager.getUI()`.
*Child list* is an element's own ordered list of children (`getControls()`), index 0 is the back-most. A *frame* is one pass of the
main loop (one rendered frame; not the 30 Hz game tick). *Tick flag* is the 10 Hz gate of rule T20.

## Inputs

The Lua calls of the "Lua-visible API" section; the window size; the clock (milliseconds); the mouse state (`spec/ui/input.md`).

## Outputs

The root list order and each child list order (observable through `UIManager.getUI()` and `getControls()`); each element's x, y,
width, height, scroll offsets, absolute position, visibility; the sequence and arguments of the Lua callbacks of section C.

## Rules

Source key. "E" means the rule was read from the game's source by the spec writer and is not oracle-confirmed. "probe X" names the
probe in `tests/oracle/ui/probes/` that observes the rule.

### A. Elements, state, numbers

T1. **Creation.** `UIElement.new(table)` makes an element tied to `table`. A fresh element has: x = 0, y = 0, width = 256, height = 256,
    visible, enabled, default drawing on, not follow-game-world, not capture, not always-on-top, not back-most, anchors top and left
    only (right and bottom off), scroll offsets 0, scrolls-children off, scrolls-with-parent on, clipped-children rendering on, draw-height
    cap off (-1), scroll height 0, play context -1, render-this-player-only -1, want-key-events off, want-extra-mouse-events off,
    force-cursor-visible off, consumes-mouse-events on (the engine default; the shipped Lua constructor overrides it, T2), empty
    name. A fresh element is in no list. Source: E; probe A_tree_defaults.
T2. **Stock instantiation (Lua).** The shipped Lua class `ISUIElement` creates the engine element lazily (on first need: `instantiate`),
    copies x, y, width, height, the four anchor flags, `wantKeyEvents` (default false), `wantMouseEvents` (default **true**, passed as
    consumes-mouse-events), `wantExtraMouseEvents` and `forceCursorVisible` from the table, stores the element in the table's field
    `javaObject`, then calls the table's `createChildren`. This is Lua behaviour (class D/A), listed because the engine relies on
    `javaObject` only through the table; the engine never reads that field. Source: shipped Lua call sites; probe A_tree_defaults.
T3. **Callback lookup.** When the engine calls a named callback on an element's table, it looks the name up like a normal Lua field read
    (own fields first, then the metatable `__index` chain), so class methods of the shipped Lua classes are found. Measured (oracle run s1-probes-20261108T041734Z-fdcc77): a double-click handler defined in the Lua class (inherited, not an own field) is found too (`input.md` I12). If the element has no table, no callback is called and the
    default result of each rule of `input.md` (I5 to I13) applies. Source: E; probe A_tree_callbacks.
T4. **Number storage.** x, y, width and height are stored as 32-bit floats (a value set from Lua is rounded to float, and reading
    returns the float widened to a double; for example setting 0.1 returns 0.10000000149011612). Scroll offsets are doubles.
    The draw-height cap and the scroll height are integers: a value set from Lua is truncated toward zero. Source: E; probe A_tree_defaults.
T5. **Absolute position.** `getAbsoluteX()` of an element with no parent is trunc(x). With a parent it is
    parent.getAbsoluteX() + trunc(x), plus trunc(parent.xScroll) when the parent's scrolls-children is on and the element's
    scrolls-with-parent is on. `getAbsoluteY()` is the same with y. "trunc" is truncation toward zero of the stored float, applied to each
    level separately (so fractional positions lose their fraction at every level). Source: E; probe A_tree_scroll.
T6. **Scroll offsets.** `setXScroll(v)` and `setYScroll(v)` store `v` unclamped. When the stored value changes (compared as doubles) and
    the table has a callback `onScrollPosChanged`, it is called as `onScrollPosChanged(table, xScroll, yScroll)` (both current offsets)
    inside a protected call. Setting the same value again calls nothing. The engine imposes no limit; the shipped Lua class clamps
    (`ISUIElement:setYScroll`). Every drawing helper of the element (T26) adds the element's own scroll offsets to the draw position, so
    an element's own drawing moves with its scroll even when no child exists. Source: E; probe A_tree_scroll.
T7. **Scrolls-children and scrolls-with-parent.** An element with scrolls-children on moves each child that has scrolls-with-parent on by
    the element's scroll offset (T5), both for drawing and for hit testing (T31, the child's position "as scrolled"). A child with
    scrolls-with-parent off stays fixed (this is how the shipped scroll bars stay put). Source: E; probe A_tree_scroll.
T8. **Anchors and resize.** Each element has four anchor flags (left, right, top, bottom; default top and left). When an element's width
    or height is changed through `setWidth` or `setHeight` to a different value, it is marked "size changed" and remembers its previous
    width and height (the previous value of the **latest** call, so two changes before the next update only report the second one's
    difference; `setWidthSilent`, `setHeightSilent`, `ignoreWidthChange`, `ignoreHeightChange` and every anchor setter reset **only the remembered size**, to the
    current size, and **leave the size-changed mark as it is**: a change followed by one of them still gets its resize pass at the next update, with no delta for the children;
    called alone on an element that is not marked, they mark nothing, as `setWidthSilent`, `setHeightSilent` and the store-only setters of T35 do not either; setting the value an element already has marks nothing).
    A new element is marked size changed when it is made, so the stock calls its `onResize` once after creation, at the first update after it was added, even when the set-up code
    calls anchor setters after the size is set, as the shipped classes do. Measured, nine cases of probe `A_tree_resize_marks` (run `resize_marks-20261111T202723Z-2f6ccf`; panel with a counting `onResize`;
    count after creation 1 in every case; change calls then 3 frames; the count added by the change in brackets): `setWidth(120)` (1), `setWidth(120)` then `setAnchorTop(true)` (1), `setWidth(120)` then `ignoreWidthChange()` (1),
    `setWidth(120)` then `setWidthSilent(120)` (1), `setWidthSilent(130)` alone (0), `setWidthOnly(130)` alone (0), `setHeight(70)` (1), `setAnchorRight(true)` alone (0), `setWidth(100)` to the same value (0). At the next update of that element (T20, only if the element is enabled) the resize pass runs for the element, in
    this order: (a) if the element has a parent that is marked size changed: let dx, dy be the parent's current size minus the parent's
    remembered size; if the element is anchored bottom and not top, y += dy; if both top and bottom, height += dy (through `setHeight`, so the
    child is itself marked size changed and remembers its previous height); if anchored right and not left, x += dx; if both left and
    right, width += dx (through `setWidth`); (b) call the table's `onResize(table, width, height)` (current width and height, protected call), if
    present; (c) run the same pass for each child, last child first; (d) clear the size-changed mark and set the remembered size to the
    current size. Because a parent runs its pass before its children's update, a child anchored to a parent sees the parent's delta
    in the same frame. Source: E; probes A_tree_anchors and A_tree_resize_marks (oracle, the nine cases above).
T9. **Size changed by a child pass.** Step (a) of T8 uses `setHeight` and `setWidth`, so a stretched child is itself marked size changed
    and its own anchored children are adjusted when the pass reaches them in (c) (the pass recurses with the child's mark still set).
    Source: E; probe A_tree_anchors.
T10. **Visibility.** `setVisible(b)` sets a flag only. An invisible element: is not drawn, and neither are its children (T22); is not
     hit-tested for input at the root level (T30) and is skipped by every child-level routine that tests visibility; is still
     updated (T20, Lua update and resize) because update looks at enabled, not visible; keeps its children visible flags unchanged.
     `isVisible()` returns only the element's own flag. Source: E; probe A_tree_visibility.
T11. **Really visible.** `isReallyVisible()` is true when the element's flag is on and, for a child, its parent's child list contains it and the
     parent is really visible, or, for a root element, the root list contains it. An element in the pending-add list (T13) is not yet
     really visible. Source: E; probe A_tree_visibility.
T12. **Enabled.** `setEnabled(false)` stops the element and its whole subtree from being drawn (T22) and from being updated (T20, including
     the resize pass and the Lua update); it does **not** stop input dispatch to visible elements (input rules do not look at enabled).
     Source: E; probe A_tree_visibility.
T12b. **Draw-height cap.** `setMaxDrawHeight(h)` (integer, truncated; -1 = off, `clearMaxDrawHeight()` sets -1) limits the vertical extent of an
     element: for root-level hit tests, `isPointOver` and the tooltip test the element counts as ending at y + min(height, cap). A child whose
     y (in its parent's coordinates, unscrolled) is at or beyond its parent's cap is not drawn (T23) and is skipped by the mouse-move routine.
     Mouse-down, mouse-up and the right-button routines refuse (return "not handled", call no Lua) when the parent's cap is set and is at or below
     the **click's y in the element's own coordinates** (the click position relative to the element, not the element's y: a quirk that only matches
     the draw rule when the element is at the parent's origin), or when the element's own cap is set and is at or below that same local y.
     The cap never clips pixels of a child that starts inside it. Source: E; probe A_tree_maxdraw.

### B. Membership, order, z-order

T13. **Root list changes are deferred.** `UIManager.AddUI(e)` and `UIManager.RemoveElement(e)` only record the request in two pending
     lists; the root list changes at the start of the next `UIManager.update` (T19 step 1) and also at the start of the fade-out
     housekeeping pass of the in-game state (`updateBeforeFadeOut`), whichever comes first. At that moment all pending removals are applied
     first, then all pending additions are appended (so each added element goes to the back of the pending order, on top of the
     list). `AddUI(e)` removes `e` from the pending-add and pending-remove lists, then puts it in **both**; the net effect of calling
     `AddUI` on an element already in the root list is that it is removed and re-appended at the top. `RemoveElement(e)` takes it out
     of the pending-add list and puts it in the pending-remove list; removing an element that is not in the root list does nothing.
     Duplicates never occur. `UIManager.clearArrays()` empties the root list and both pending lists immediately. Source: E; probe
     A_tree_add_remove.
T14. **Only parentless elements may be in the root list.** During `update`, a root-list element that has a parent is removed from the root
     list and an engine error is raised, which aborts that frame's UI update at that point (nothing after it, including input routing and
     Lua `update` callbacks, runs that frame) and is logged. The shipped Lua never does this on purpose. Source: E; not probed (a probe would
     raise an engine error and invalidate the run).
T15. **Child list.** `AddChild(c)` appends `c` at the end of the parent's child list (front-most) and sets `c`'s parent; it does not remove
     `c` from a previous parent's list and does not check for duplicates (the shipped Lua detaches first). `RemoveChild(c)` removes the first
     occurrence from the list and clears the parent. `ClearChildren()` empties the list but does **not** clear the removed children's parent
     links (they keep computing absolute positions through the old parent). `RemoveControl(c)` is the same as `RemoveChild`. Source: E; probe
     A_tree_add_remove.
T16. **Order meaning.** Both lists are drawn in index order (index 0 first, so lowest index is behind) and searched for input from the last
     index down (the front-most element is asked first).
T17. **Per-frame reorder of the root list** (inside `UIManager.update`, after T13), four passes in this order:
     (1) Walking from the end of the list to the start: an element that has a parent is handled by T14; an element that follows the game
     world is remembered (the remembered ones are in front-to-back order); the object tooltip element, if it is in the list, is moved to the
     end of the list.
     (2) Walking from the start: every element that is always-on-top, or that was asked to come to the top since the last reorder (T18), is
     taken out and then all of them are re-appended at the end in the order in which the walk found them, so their relative order is kept and they sit
     in front of every other element (an element that is both is simply re-appended). The ask-to-come-to-top list is then emptied.
     (3) Walking from the start: every back-most element is moved to index 0, one after the other. A single back-most element stays at the back; with two or more the pass reverses their relative order, so **their order flips at every update** (measured, run s4-probes-20261108T044532Z-b38ed1 `A_tree_backmost_flip`: with two back-most elements the order alternates on every frame, with three they alternate between indexes 2,1,0 and 0,1,2; the first run's single sample was one phase).
     (4) Each remembered follow-game-world element is moved to index 0 in the order remembered, which keeps their relative order and puts the
     whole group at the very back of the list, behind back-most elements.
     So the final order is: follow-game-world elements, then back-most elements (reversed among themselves), then ordinary elements in their
     previous order, then raised elements, then always-on-top elements. Source: E; probe A_tree_zorder.
T18. **bringToTop.** `e:bringToTop()` (engine method on the element): (1) always records `e` in the global ask-to-come-to-top list; (2) if
     `e` has a parent, also records it in the parent's own list. A root element is moved to the top at the next `UIManager.update`
     reorder (T17), so a call made during input handling of frame N is visible in the root order from frame N+1's update and drawn from
     frame N+1. A child is moved to the end of its parent's child list when the parent is next updated (T20; the parent must be enabled),
     which is later in the same frame as the call if the call happened during input handling (input runs before element updates), so the
     child is drawn raised in frame N. Moving keeps the relative order of several raised children as they stand in the child list (not the
     order of the calls). A second form, `parent:BringToTop(child)`, moves the child to the end of the parent's child list at once.
     Source: E; probe A_tree_zorder.
T19. **Whole-frame order of UI update.** `UIManager.update` runs once per frame, from the per-frame logic, after the mouse state and the
     keyboard state have been refreshed and before the world and game-state update. It does not run when UI is suspended. Steps in
     order: 1 apply pending root list changes (T13); 2 decrease the global fade counter by one and every player's fade counter by one (W10);
     3 advance every player's blink animation (W12); 4 set the **tick flag** if at least 100 ms have passed since the last time it was set
     (T20); 5 reorder the root list (T17); 6 route mouse buttons, the world click events, the wheel and mouse movement (`spec/ui/input.md`);
     7 call `update()` of every root element in list order (T20); 8 update the tooltip (`spec/ui/windows-and-widgets.md` W1 to W2); 9 zoom keys.
     Source: E; probe A_tree_update_order.
T20. **Element update.** For an enabled element: (1) move raised children (T18) to the end of the child list; (2) if the tick flag is set and
     the table has `update`, call `update(table)` (so shipped `update` callbacks run at most 10 times a second, about every 6th frame at 60
     frames per second, and all elements see the same tick flag in a frame; the callback is called for **invisible** elements too);
     (3) if the element is marked size changed, run the resize pass (T8) and clear the mark; (4) update each child in list order (back to front).
     A disabled element does none of this for itself or its subtree. A parent's `update` callback therefore runs before its
     children's. Source: E; probe A_tree_update_order.
T21. **Tick flag value.** The flag is set in a frame when `now - lastTickTime >= 100` ms, and then `lastTickTime = now`; otherwise it
     is clear. The global "milliseconds since last update" (`UIManager.getMillisSinceLastUpdate()`) reports min(now - lastTickTime
     at the time the flag was set, 1000). Source: E; probe A_tree_update_order.

### C. Render pass and callbacks

T22. **Root render** (`UIManager.render`, once per frame inside the UI frame, only if the UI is not suspended and, when the UI is drawn
     into an off-screen buffer, only on frames where that buffer is refreshed): resets the clip nesting counter (T25) to 0; runs the global
     UI transition clock update; fires the Lua event `OnPreUIDraw` (only on the main Lua thread); draws the full-screen fade overlays in
     the order of W11; then draws every root element in list order (index 0 first) for which: the element's default drawing is on, it does not follow the game world,
     and (it ignores loss of control or the tutorial is not holding control). Errors raised by one element's render do not stop later elements.
     Then the object tooltip is drawn (it is excluded from the loop by having default drawing off), then the "game paused" label (W3), then the
     overlays that come after the UI (W11), then `OnPostUIDraw` (main Lua thread only). Source: E; probe A_tree_render_order.
T22b. **Render frequency.** The root render of T22 does not run on every frame when the UI is drawn into an off-screen picture (default on); see `windows-and-widgets.md` W20. Elements' `prerender` and `render` callbacks therefore run at most `uiRenderFPS` (default 60) times a second, while `update` (T20) runs every frame for the tick gate (10 Hz) and the engine parts. Source: E; probe A_widgets_uirate.
T23. **Element render.** `render()` on an element does nothing if it is disabled or invisible. Otherwise: (1) skipped if the parent's draw-height cap (T12b)
     is set and not above this element's y; (2) skipped if the parent has "render clipped children" off and the element's absolute y range does
     not intersect the parent's absolute y range (entirely above or entirely below); (3) call table `prerender(table)` if present (any engine
     error is swallowed); (4) render each child in list order; (5) call table `render(table)` if present. So drawing order for
     one element is: its prerender, then each child (recursively), then its own render. Source: E; probe A_tree_render_order.
T24. **Callback summary (engine to table).** In the order of section C and D, with arguments (after the table itself): `prerender()`, `render()`,
     `update()`, `onResize(width, height)`, `onScrollPosChanged(xScroll, yScroll)`, `onMouseDown(x, y)`, `onMouseUp(x, y)`,
     `onMouseDownOutside(x, y)`, `onMouseUpOutside(x, y)`, `onRightMouseDown(x, y)`, `onRightMouseUp(x, y)`, `onRightMouseDownOutside(x, y)`,
     `onRightMouseUpOutside(x, y)`, `onMouseMove(dx, dy)`, `onMouseMoveOutside(dx, dy)`, `onMouseWheel(del)`, `onMouseDoubleClick(x, y)`,
     `onFocus(x, y)`, `onMouseButtonDown(button)`, `onKeyPress(key)`, `onKeyRepeat(key)`, `onKeyRelease(key)`, `isKeyConsumed(key)`.
     Argument conventions are in `spec/ui/input.md`. All are called with the table as first argument, inside a protected call; an error in
     a callback is reported by the normal Lua error path and the engine carries on with the default for that rule.
T25. **Clipping is not automatic.** The engine clips nothing by itself: a child is drawn in full wherever it is, even outside its parent's
     rectangle, unless (a) the parent's draw-height cap or "render clipped children" off skips it (T23) or (b) Lua clips with the stencil calls.
     `setStencilRect(x, y, w, h)` (element-local rectangle; the element's absolute position is added and its scroll offset is **not**; the four values
     are truncated to integers) turns on a stencil clip that intersects with the clips already active: each call
     raises a nesting level by one and later drawing is restricted to the intersection of all active rectangles (a pixel must be inside every one);
     `clearStencilRect()` lowers the level by one, and at level 0 stencil and alpha tests are switched off; `repaintStencilRect(x, y, w, h)` re-marks
     the area at the current level; `suspendStencil()` and `resumeStencil()` switch the test off and on without changing the level;
     `setStencilCircle(x, y, w, h)` uses a circular mask (texture `media/ui/circle.png`). The level counter is reset to 0 at the start of every
     root render. The buffer holds 8 bits: nesting deeper than 255 is not meaningful. `clampToParentX(x)` and `clampToParentY(y)` return an
     absolute coordinate clamped into the absolute rectangle of the parent chain (each ancestor clamps against its own parent); with no parent they
     return the input. The shipped list boxes use these to clip scrolled content. Source: E; probe A_tree_clip (pixel colours via `P.shot`).
T26. **Drawing helpers.** Every `Draw*` method of an element draws at element-local position + absolute position + own scroll offsets, and does nothing
     if the element is invisible. Final coordinates passed to the renderer are truncated to integers for textures, rectangles and text; the line
     and polygon helpers truncate lines and not polygons. Text is skipped when top + 100 < 0 or top > 4096 (top = integer y after scroll); textures
     (`DrawTexture`, `DrawTextureCol`, `DrawTextureScaledCol`, sub-texture draws) are skipped when top + height < 0 or top > 4096. A `nil` texture draws a
     solid-colour rectangle. The text shown by `DrawText*` is not clipped horizontally. Source: E; probe A_tree_clip.
T27. **Player context and render filter.** `setPlayerContext(n)` stores a number (default -1); the engine itself does not use it. `setRenderThisPlayerOnly(n)`
     (default -1 = all) limits the element to one local player's pass, but only for elements that follow the game world (T28); for ordinary
     elements it has no effect. Source: E; probe A_tree_defaults.
T28. **Follow-game-world elements.** An element with follow-game-world on is not drawn by the root render. It is drawn in each local player's
     world-text pass (once per local player, in list order) if visible and (render-this-player-only is -1 or equals that player's index). Such
     elements are moved to the front of the root list (T17) and are excluded from loss-of-control gating in the same way as others (T22). Source: E;
     not probed (needs a world).
T29. **Loss of control.** While the tutorial holds player control, root elements that do not set ignore-loss-of-control are skipped by the root
     render, by mouse routing, by mouse-wheel, and by the move test. Source: E; not probed (tutorial only).

### D. Hit testing helpers

T30. **isOverElement (root level).** A root element is "over" a point (mx, my) in window pixels when `x <= mx < x + width` and `y <= my < y + height`
     (float comparisons on the unrounded values; the upper bounds exclusive). In the mouse-button routing the draw-height cap replaces the height by
     min(height, cap) when set. Source: E; probe A_input_down_dispatch.
T31. **Child hit test inside a parent's routing.** Parent-local coordinates (x, y) are compared with the child's scrolled position (quirk Q202)
     (T5, the child's x plus the parent's xScroll when the parent scrolls children and the child scrolls with it): the child is hit when
     `x > cx && y > cy && x < cx + w && y < cy + h` for left-button press (strict: the first row and column of pixels do **not** hit) and
     `x >= cx && y >= cy && x < cx + w && y < cy + h` for left-button release and for both right-button events (inclusive at the top-left),
     or when the child is capturing. The mouse-wheel and mouse-move child tests use absolute coordinates and `>=`/`<`. Source: E; probe
     A_input_down_dispatch (edge pixel).
T32. **isPointOver(sx, sy).** True when the element is visible, the point is inside the element's absolute rectangle (`0 <= local x < width` on the unrounded width, `0 <= local y < height` with the height truncated to an integer and capped by
     the draw-height cap; local = point minus absolute position, no scroll term), and no element in front of it
     covers the point: for a root element, no later root element for which `isPointOver` is true; for a child, no later sibling that is visible
     and consumes mouse events whose absolute rectangle (cap honoured) holds the point, and then the parent's `isPointOver` must also be true.
     `isMouseOver()` is `isPointOver` at the current mouse position. Source: E; probe A_input_mouseover.
T33. **Names.** `getUIName()` returns the name set by `setUIName`; else, for a table with a `Type` field, `Type` (with `": " name` appended when the
     table has a `name` field); else `"UI: " + a number`. Source: E; probe A_tree_defaults.

### E. Lua-owned behaviour (listed so nobody re-specifies it in the engine)

T34. The shipped Lua classes `ISUIElement`, `ISPanel`, `ISScrollBar`, `ISScrollingListBox`, `ISCollapsableWindow` and so on implement, with the primitives
     above: keep-on-screen clamping of root elements in `setX`/`setY`/`setWidth`/`setHeight` (using `getCore():getScreenWidth()` and `getScreenHeight()`),
     docking layout (`doLayout`), the `children` and `childrenInOrder` tables, ID numbering of elements, scroll bar sizing and the clamping of scroll
     offsets, mouse-wheel scrolling of lists, window dragging with `moveWithMouse`, and `setCapture` use for drags. None of these is an engine rule; a Rust engine
     gets them by running the shipped Lua. They matter to the engine only through the callbacks and results fixed in this spec and `input.md`.

### F. Remaining element and manager members (added in the second pass)

T35. **Small element members.** `ButtonClicked(name)` stores `name` as the element's "clicked value" (`setClickedValue`, `getClickedValue` read and write it); the generic element does nothing else with it (quirk Q205)
     (subclasses such as the speed controls override `ButtonClicked`, V4). `setControls(list)` calls itself without end and overflows the stack: nothing may call it; `getControls()` returns the live child list.
     `onresize()` (lower case) does nothing; `onResize()` is the pass of T8. `setWidthOnly(w)` / `setHeightOnly(h)` store the size without marking the element size changed and without touching the remembered size.
     `getXScrolled(parent)` / `getYScrolled(parent)` return x (y) plus the parent's unrounded scroll offset when the parent scrolls children and this element scrolls with its parent, else x (y); they are floats added to a double, not truncated (T5 truncates). `getTable()` / `setTable(t)` read and replace the
     linked table (the next callback lookup uses the new table). `StartOutline(tex, thickness, r, g, b, a)` switches on the outline shader when it is available, with that colour and a step size of `thickness` over the texture's original size, and remembers that it did;
     `EndOutline()` ends the shader only if `StartOutline` did switch it on. Source: E; probe A_tree_defaults, A_tree_scroll.
T36. **Draw helper geometry** (all in element-local coordinates; position = local + absolute position + own scroll, T26; "offset" is the texture's trim offset). `DrawTexture(tex, x, y, a)`: position plus the offset, size = the texture's trimmed size, skipped when top + height < 0 or top > 4096; no colour change.
     `DrawTextureScaled(tex, x, y, w, h, a)` and `DrawTextureScaledCol/Color`: no offset, size (w, h) truncated, no cull for the first. `DrawTextureScaledUniform(tex, x, y, s, r, g, b, a)`: offset times s added, size = trimmed size times s, truncated.
     `DrawTextureScaledAspect(tex, x, y, w, h, ...)`: ratio = min(w / original width, h / original height) with the **untrimmed** original size, drawn size = trimmed size times ratio, centred on the box (x -= (drawnW - w) / 2); `...Aspect2` uses the trimmed size for the ratio and the unrounded draw call;
     `...Aspect3` uses max instead of min (covers the box, no clipping). `DrawTextureIcon(tex, x, y, w, h, r, g, b, a)`: ratio = min(w / original width, h / original height); offset times ratio truncated and added; size = trimmed size times ratio truncated (not centred).
     `DrawTextureIconMask(tex, fill, x, y, w, h, r, g, b, a)`: same fit, then only the bottom `max(fill, 0.15)` fraction of the icon (height truncated) is drawn, with the matching bottom part of the texture. `DrawTexturePercentage(tex, f, x, y, w, h, ...)`: the left `f` fraction of the width (truncated) with the matching left part of the texture;
     `DrawTexturePercentageBottomUp`: the bottom `f` fraction. `DrawUVSliceTexture(tex, x, y, w, h, colour, u0, v0, u1, v1)`: draws the sub-rectangle (u0..u1, v0..v1 as fractions of the texture) scaled so that the whole texture would be w by h; texture coordinates are cut to three decimals;
     the scroll is added as an integer. `DrawTextureTiled(tex, x, y, w, h, ...)`: tiles of the texture's trimmed size from (x, y) in rows, the last tile of a row or column cut to fit; `...TiledX` and `...TiledY` one axis only; `...TiledYOffset` starts the first row at the texture row `y mod height`.
     `DrawTextureAngle(tex, cx, cy, angle, ...)`: a quad of the trimmed size centred on (cx, cy), rotated by `angle` degrees plus 180. `DrawItemIcon(item, x, y, a, w, h)`: skipped if the item has no icon; the item's colour tints the icon unless the item has a colour-mask picture (then white, followed by the mask picture in the item colour via the mask fill);
     an item holding a fluid with a fluid-mask picture draws the icon, then the fluid mask filled to amount / capacity in the fluid's colour. `DrawScriptItemIcon(scriptItem, ...)`: aspect fit tinted with the script item's colour. `drawTextWithBackground(font, text, x, y, r, g, b, a, padX, padY, bgR, bgG, bgB, bgA)`: a rectangle at (x - padX, y - padY) of size
     (text width + 2 padX, font height + 2 padY) in the background colour, then the text. `DrawText`, `DrawTextCentre`, `DrawTextRight` anchor the text at its left, centre, right edge at x; `DrawTextUntrimmed` does not cull. Source: E; probe A_tree_clip (pictures), A_widgets_layout (text sizes).
T37. **Manager members not covered above.** `CloseContainers()` / `closeContainers()` do nothing. `UIManager.DrawTexture(tex, x, y)` and `(tex, x, y, w, h, alpha)` draw in window pixels with the texture's trim offset added and the position truncated (no element, no scroll). `CreateFBO(w, h)` (re)creates the off-screen UI picture when
     off-screen UI is on and the picture is missing or has another size (destroying the old one), and turns off-screen UI off for good if creation fails or if the engine runs in safe mode; `createTexture(w, h, test)` builds a picture of that size (with test = true it builds and destroys it and returns nil). `isFBOActive()` and the static field `useUiFbo` say whether
     off-screen UI is in use; `uiTextureContentsValid` says the picture holds a refreshed UI. `getDoneTutorials()` returns the live list of finished tutorial names and `setDoneTutorials(list)` replaces its content with a copy. `UI` is the root list (T13) and `setUI(list)` replaces its content at once, bypassing the pending lists.
     `setPlayerInventory(i, inventoryPanel, lootPanel)` and `setPlayerInventoryTooltip(i, inventoryTooltip, lootTooltip)` record the panels of **player 0 only** (calls for other indices do nothing); `isMouseOverInventory()` is true when a recorded tooltip is under the pointer (`isMouseOver`), or when both panels are recorded and
     either has no draw-height cap and is under the pointer; false otherwise. `isRendering()` is true while the root render walks the root list; `isUpdating()` is true from the start of the mouse-button routing to the end of the tooltip update inside the UI update. The static field `suspend`, when true, makes both the UI update and the root render do nothing.
     `tableget(table, key)` reads a field of a Lua table through the default thread (honouring metatables), nil for a nil table; `getDefaultThread()` returns the main Lua thread (set on first use; the debugger loop swaps in the debugger's thread while it runs and restores it); the debugger loop runs at most 60 frames a second (`DEBUGGER_FPS`), is entered by
     `debugBreakpoint(file, line)` only when the show-debugger-on-error flag (`setShowLuaDebuggerOnError`, `isShowLuaDebuggerOnError`) is on and the game is not loading, and swaps in a separate UI list while it runs; it is a debugging tool and is not specified further. `new()` makes a manager object that nothing uses. `getBlack()` / `setBlack(tex)` read and replace
     the black texture used by fades (loaded on first render from the shared texture `black.png`). Source: E; probes A_tree_add_remove (UI, setUI), A_widgets_cursor (getters).
T38. **Picking members.** `getPicked()` returns the world object pick of the last unconsumed pointer frame (a copy; `setPicked(p)` stores a copy, nil clears), `getLastPicked()` / `setLastPicked(obj)` the object of the tooltip logic (W1). `getTileFromMouse(x, y, z)` converts window pixels to the isometric tile at level z with the first player's projection and the
     view offset (the projection spec), stores the floor of the tile coordinates in the "picked tile" and the fraction in the "picked tile local" (both readable with `getPickedTile()`, `getPickedTileLocal()` and settable with the matching setters) and returns the picked tile; the UI update calls it every frame in which nothing consumed the pointer move and a camera character exists, with the
     scaled pointer position and the first player's floor level. `getRightDownObject()` / `setRightDownObject(obj)` hold the object on which the right button went down for the release call (`input.md` I11). Source: E; not probed (world).

T39. **`getISUIStackTrace(maxDepth)`.** Global called by every shipped element constructor (`ISUIElement:new` stores the result as the element's creation call stack; 3,287 calls in the call census, 12 per boot frame). It returns a string of the engine call stack, one frame per line (tab separated), at most `maxDepth` frames deep, **only** when the engine runs in debug mode and the debug channel for UI stack traces is on; otherwise it returns nil without doing any work. In the stock release client it returns nil. Source: E (call census s3-census-20261108T043843Z-ed5c15 for the call count); probe A_census_misc.

## Oracle results (runs s1-probes-20261108T041734Z-fdcc77, s4-probes-20261108T044532Z-b38ed1, s5-probes-20261108T050658Z-7998f0, s6-probes-20261108T051831Z-a65a3e; checker `tests/oracle/ui/check_A.py`)

Verdicts: **verified** = every observable claim agreed, **partly** = what was measured agreed and the missing corner is named, **source-only** = not observed (reason given). Where an earlier statement was contradicted, the rule text above is the corrected one and the verdict is for the corrected rule. Measured numbers are those of the latest run named in the row.

| ledger id | verdict | measured / reason |
|---|---|---|
| ui.tree.create.001 | verified | 29 defaults equal |
| ui.tree.create.002 | partly | Lua-owned (shipped ISUIElement); no engine rule to measure |
| ui.tree.callback.001 | verified | class-level prerender/render/update found: {'prerender': 30, 'render': 30, 'update': 5}; an inherited class-level onMouseDoubleClick handler is called too (the pre-run rule said own field only; corrected) |
| ui.tree.callback.002 | partly | onResize(260,100) after setWidth(260); onScrollPosChanged(0,-5),(-2,-5); same value twice = one call / not observed: mouse/key callback arguments (see input rules) |
| ui.tree.number.001 | verified | maxDraw 12.9 -> 12, scrollHeight -3.7 -> -3; setX(0.1) reads 0.10000000149011612 and setWidth(16777217) reads 16777216 (32-bit float storage) |
| ui.tree.abs.001 | verified | child (10.7,20.9) in parent (100,100) -> 110,120; scroll (-4.2,-30.6) -> 106,90 (truncated scroll); scrollWithParent off -> 110,120 |
| ui.tree.scroll.001 | verified | callbacks ['0,-30.6', '-4.2,-30.6'] (value stored unclamped, same value = no call) |
| ui.tree.scroll.002 | verified | children move by the truncated scroll when scrollChildren; fixed child unchanged |
| ui.tree.anchor.001 | verified | parent +40,+30: bottom/right child moved (+40,+30), stretch child +40,+30; two setWidth calls before an update: only the last delta (+50) applied; nothing moves before the update |
| ui.tree.anchor.002 | partly | grandchild (right+bottom anchors) followed the stretched child: 40x20 -> 80x50; setWidthSilent propagates nothing / not observed: anchor setters resetting the remembered size |
| ui.tree.visible.001 | partly | visible: render 40/frames 40, updates 6; parent hidden: render 0, updates 7; child hidden: child render 0, child updates 6 / not observed: root-level input skipping of invisible elements |
| ui.tree.visible.002 | verified | not really visible before/at the add frame, child of hidden parent isVisible true but isReallyVisible false, false after removal |
| ui.tree.enable.001 | partly | disabled parent: render 0, update 0 for parent and child over 40 frames / not observed: input still dispatched to a disabled element |
| ui.tree.maxdraw.001 | partly | cap 100: child at y=10 rendered 20 times, child at y=120 rendered 0; pointer below the cap inside the rectangle: isPointOver false, true after clearing / not observed: refusal of presses by local y |
| ui.tree.root.001 | verified | AddUI/RemoveElement take effect at the next frame; AddUI of a listed element re-appends it on top; RemoveElement cancels a pending add; add order kept (0,1,2) |
| ui.tree.root.002 | source-only | not probed: a parented root element raises an engine error that would invalidate the run |
| ui.tree.child.001 | verified | AddChild appends; RemoveChild clears parent; ClearChildren empties the list and keeps parent links |
| ui.tree.zorder.001 | verified | raised A on top keeping order of the rest; always-on-top B above it; back-most E,F at the back; two back-most elements swap order at every update (A_tree_backmost_flip); the s1 sample E<F was one phase of that alternation |
| ui.tree.zorder.002 | verified | root and child raise take effect one frame later; several raised children keep list order not call order; a disabled parent defers the child raise until enabled |
| ui.tree.update.001 | partly | within one frame: Lua update, then the resize pass, then prerender/render / not observed: fade/blink counters, mouse routing order, tooltip step |
| ui.tree.update.002 | verified | update order parent, child1, child2 (hidden child still updated), next root |
| ui.tree.update.003 | verified | 20 tick updates in 120 frames (1999 ms), every gap between 99 and 104 ms (a frame is 16.7 ms: the gate fires on the first frame at or after 100 ms), median 100, getMillisSinceLastUpdate()=100 |
| ui.tree.render.001 | partly | OnPreUIDraw first, roots in list order, OnPostUIDraw last / not observed: fade overlays, tooltip, paused label order |
| ui.tree.render.002 | partly | 180 renders in 180 frames at 60.0 frames/s with uiRenderFPS=60, offscreen=True / not observed: frame rates above uiRenderFPS (the accumulator) |
| ui.tree.render.003 | partly | A.prerender, children (each pre+render), A.render / not observed: render-clipped-children rule |
| ui.tree.clip.001 | partly | clip 1 = (210..259)^2, nested clip 2 starts at 230: green only in the intersection (230..259)^2; a child extends beyond its parent unclipped (blue at 350,350, none at 362) / not observed: clamp helpers, stencil level reset, circle clip |
| ui.tree.draw.001 | source-only | cull constants (4096, 100) need a pixel probe at element level (open question T-Q1) |
| ui.tree.player.001 | partly | play context and render-this-player-only stored / not observed: the follow-game-world filter |
| ui.tree.follow.001 | source-only | needs a world with a follow-game-world element |
| ui.tree.control.001 | source-only | tutorial control loss cannot be set up headless |
| ui.tree.hit.001 | verified | a root at (500,100) 100x100: first pixel (500,150) hit at (0,50), last pixel (599,199) hit at (99,99), the pixels (600,200) and (499,150) are outside; press and release, left and right alike; the top-left pixel (100,100) of another root is hit too: x0 <= x < x0 + w, y0 <= y < y0 + h |
| ui.tree.hit.002 | verified | child at (20,20) in its parent, pointer on its first pixel (120,120): a left PRESS misses it (the parent handles it at (20,20), the child only gets the outside call), the left RELEASE hits it at (0,0) and the right press and release hit it at (0,0); one pixel further in (121,121) the left press hits it at (1,1) |
| ui.tree.hit.003 | verified | a non-consuming sibling above does not hide the one below; a CONSUMING sibling above does (k1 false, k2 true at the overlap); a non-consuming root above hides the root below; the draw-height cap limits isPointOver |
| ui.tree.name.001 | verified | Type, 'Type: name', explicit name, 'UI: n' fallback |
| ui.tree.lua.001 | partly | Lua-owned |
| ui.tree.misc.001 | source-only | setWidthOnly, outline shader, clicked value not probed |
| ui.tree.draw.002 | partly | pink-fill boxes (unscaled 19x12): aspect3 max/orig 53x34, scaled 40x20 30x10, aspect2 trimmed 33x21, aspect min/orig 27x16, uniform x2 38x24; tiled hearts pitch 25 x 23 with the last column cut / not observed: mask/percentage/uv-slice/angle/text-with-background pictures |
| ui.tree.manager.001 | source-only | manager members (suspend, setUI, inventory registration) not probed |
| ui.tree.pick.001 | source-only | needs a world |
| ui.tree.coverage.001 | partly | static coverage table against surface.txt |
| ui.tree.stacktrace.001 | partly | release client: getISUIStackTrace(9) is nil (debug=false) / not observed: debug-mode output |

## Quirks

Q-tree-1. A child whose own `onMouseDownOutside` is called by a parent's routing gets **parent-local** coordinates, not its own, and does not forward to
its children (`input.md` I8). Q-tree-2. The two hit test conventions of T31 (strict at the top-left for press, inclusive for release). Q-tree-3. `ClearChildren`
leaves parent links (T15). Q-tree-4. The remembered size of T8 reports only the latest change. These are copied as they are; the registry row for each is
to be added when the implementer tags the code (`docs/parity/fixes.md` has no entry yet; they are not proposed as fixes).

## Ranges and edge cases

- Coordinates may be negative or fractional; absolute positions truncate (T5). No clamping of x, y, width, height happens in the engine (negative widths are
  stored; hit tests then never succeed).
- The root list may hold elements outside the window; they stay in all passes (T24 cull aside).
- A child added to a parent that is not in any list is never drawn, updated or hit tested, and `isReallyVisible` is false for it.
- Removing an element from the root list does not remove its children; they leave the passes because the parent is not reached.
- Calling `AddUI` for an element during the render pass or during its own callback only edits the pending lists; no list is changed under iteration at root level.
  Child lists are edited at once and the loops re-read sizes where the source does (`onMouseUp` clamps its index after each child), otherwise a callback that removes
  siblings during iteration can skip or repeat children; this is not specified further.

## Randomness

None.

## Lua-visible API

Class `UIElement` (instance methods the shipped Lua calls; all public methods are visible): `new(table)`, `AddChild`, `RemoveChild`, `RemoveControl`,
`ClearChildren`, `getControls`, `getParent`, `setParent`, `setVisible`, `isVisible`, `isReallyVisible`, `setEnabled`, `isEnabled`, `getX`, `getY`, `setX`, `setY`,
`getWidth`, `getHeight`, `setWidth`, `setHeight`, `setWidthSilent`, `setHeightSilent`, `setWidthOnly`, `setHeightOnly`, `ignoreWidthChange`, `ignoreHeightChange`,
`getAbsoluteX`, `getAbsoluteY`, `getXScrolled`, `getYScrolled`, `getXScroll`, `getYScroll`, `setXScroll`, `setYScroll`, `getScrollHeight`, `setScrollHeight`,
`getScrollChildren`, `setScrollChildren`, `getScrollWithParent`, `setScrollWithParent`, `setRenderClippedChildren`, `getMaxDrawHeight`, `setMaxDrawHeight`,
`clearMaxDrawHeight`, `isAnchorTop`, `isAnchorLeft`, `isAnchorRight`, `isAnchorBottom`, `setAnchorTop`, `setAnchorLeft`, `setAnchorRight`, `setAnchorBottom`,
`bringToTop`, `BringToTop`, `setAlwaysOnTop`, `isAlwaysOnTop`, `backMost`, `isBackMost`, `setFollowGameWorld`, `isFollowGameWorld`, `setDefaultDraw`, `isDefaultDraw`,
`setPlayerContext`, `getPlayerContext`, `setRenderThisPlayerOnly`, `getRenderThisPlayerOnly`, `setCapture`, `isCapture`, `setIgnoreLossControl`, `isIgnoreLossControl`,
`setConsumeMouseEvents`, `isConsumeMouseEvents`, `setWantKeyEvents`, `isWantKeyEvents`, `setWantExtraMouseEvents`, `isWantExtraMouseEvents`, `setForceCursorVisible`,
`isForceCursorVisible`, `isMouseOver`, `isPointOver`, `isOverElement`, `clampToParentX`, `clampToParentY`, `onResize`, `setStencilRect`, `setStencilCircle`, `clearStencilRect`,
`repaintStencilRect`, `suspendStencil`, `resumeStencil`, `getTable`, `setTable`, `getUIName`, `setUIName`, `setClickedValue`, `getClickedValue`, `ButtonClicked`, and the
`Draw*` family (`DrawText`, `DrawTextCentre`, `DrawTextRight`, `DrawTextUntrimmed`, `DrawTexture`, `DrawTextureCol`, `DrawTextureColor`, `DrawTextureScaled`,
`DrawTextureScaledUniform`, `DrawTextureScaledAspect`, `DrawTextureScaledAspect2`, `DrawTextureScaledAspect3`, `DrawTextureScaledCol`, `DrawTextureScaledColor`, `DrawTextureAngle`,
`DrawTextureTiled`, `DrawTextureTiledX`, `DrawTextureTiledY`, `DrawTextureTiledYOffset`, `DrawTexturePercentage`, `DrawTexturePercentageBottomUp`, `DrawSubTextureRGBA`,
`DrawUVSliceTexture`, `DrawTextureIgnoreOffset`, `DrawTexture_FlippedX`, `DrawLine`, `DrawPolygon`, `DrawItemIcon`, `DrawScriptItemIcon`, `DrawTextureIcon`,
`DrawTextureIconMask`, `drawTextWithBackground`, `StartOutline`, `EndOutline`).
Class `UIManager` (static): `AddUI`, `RemoveElement`, `getUI`, `setUI`, `clearArrays`, `init`, `resize`, `update`, `render`, `bringToTop` is not exposed, `isModalVisible`,
`getMillisSinceLastUpdate`, `getSecondsSinceLastUpdate`, `getMillisSinceLastRender`, `getSecondsSinceLastRender`, `DrawTexture`.
Events: `OnPreUIDraw`, `OnPostUIDraw`, `OnCreateUI`, `OnRenderTick`, `OnResolutionChange`.

## Harness

Harness name `ui_tree`. Scenario family: the probes `A_tree_*.lua` run in the stock client (context menu or world as marked in each file); the runner compares the emitted JSON
lines with the Rust engine's replay of the same probe. Pictures (T25, T26) go through the screenshot comparison with the render similarity floor.

## Examined / not examined

Examined (source): the generic element class (state, hierarchy, update, render, resize, scroll, z-order, hit-test helpers, text-entry-independent), the root manager
(lists, per-frame order, render order, fade clock), the shipped Lua base classes `ISUIElement` and `ISPanel` for their calls into the engine.
Not examined: the other engine-made widgets as trees (`AtomUI*` family used by the newer data-driven layouts, `UI3DModel`, `UI3DScene`, the clock, the moodles, the speed controls,
the debug console, the old Java dialog widgets other than the modal dialog (only the modal flag matters, see windows spec), the nine-grid frame). Not examined: the
exact behaviour of an engine error inside the root loop beyond T14 (stack traces, whether the exception handler continues), thread interplay between the UI frame
and the off-screen UI buffer beyond the single sentence in T22, the Java-side helper that can build a Lua element table without Lua (a second way to create an element; not
reached by the shipped Lua flow read here). The 4096 pixel cull constant of T26 is the same for all helpers read but each helper has its own variant: this spec lists the
common ones; an implementer should treat the variants as unspecified until the probe A_tree_clip has run.

Source-only after oracle run s1-probes-20261108T041734Z-fdcc77, with the reason: T14 (an engine error would invalidate a run), T26 cull constants (needs an element-level pixel probe), T28 and T29 (need a world element and the tutorial), T30 and T31 edge pixels (the run's edge cases were lost to a click on the main menu; `A_input_down_dispatch` now has a blocker panel), T35 and T37 members (not probed), T38 (needs a world), T4 float rounding (the result emitter prints the shortest decimal, `A_tree_float` compares with %.17g), T12 input to a disabled element, T12b press refusals, T10 root-level input skipping of invisible elements, T22 fade/tooltip/label order, T22b above 60 frames per second.

## Coverage of the Lua-visible members of `UIElement` and `UIManager`

Every public member name listed for `UIElement` (instance methods) and for the `UIManager` class table in `.local/lua-api/surface.txt` (rows `class` and `table`), without the JDK members (`equals`, `getClass`, `hashCode`, `notifyAll`, `toString`, `class`), and the rule that covers it. Ids beginning with I are in `input.md`, W in `windows-and-widgets.md`, V in `widgets-java.md`. "Not covered" is written where no rule exists; none remains.

### UIElement (160 names)

| member | rule |
|---|---|
| AddChild | T15 |
| BringToTop | T18 |
| ButtonClicked | T35 |
| ClearChildren | T15 |
| DrawItemIcon | T26/T36 |
| DrawLine | T26/T36 |
| DrawPolygon | T26/T36 |
| DrawScriptItemIcon | T26/T36 |
| DrawSubTextureRGBA | T26/T36 |
| DrawText | T26/T36 |
| DrawTextCentre | T26/T36 |
| DrawTextRight | T26/T36 |
| DrawTextUntrimmed | T26/T36 |
| DrawTexture | T26/T36 |
| DrawTextureAngle | T26/T36 |
| DrawTextureCol | T26/T36 |
| DrawTextureColor | T26/T36 |
| DrawTextureIcon | T26/T36 |
| DrawTextureIconMask | T26/T36 |
| DrawTextureIgnoreOffset | T26/T36 |
| DrawTexturePercentage | T26/T36 |
| DrawTexturePercentageBottomUp | T26/T36 |
| DrawTextureScaled | T26/T36 |
| DrawTextureScaledAspect | T26/T36 |
| DrawTextureScaledAspect2 | T26/T36 |
| DrawTextureScaledAspect3 | T26/T36 |
| DrawTextureScaledCol | T26/T36 |
| DrawTextureScaledColor | T26/T36 |
| DrawTextureScaledUniform | T26/T36 |
| DrawTextureTiled | T26/T36 |
| DrawTextureTiledX | T26/T36 |
| DrawTextureTiledY | T26/T36 |
| DrawTextureTiledYOffset | T26/T36 |
| DrawTexture_FlippedX | T26/T36 |
| DrawTexture_FlippedXIgnoreOffset | T26/T36 |
| DrawUVSliceTexture | T26/T36 |
| EndOutline | T35 |
| RemoveChild | T15 |
| RemoveControl | T15 |
| StartOutline | T35 |
| backMost | T17 |
| bringToTop | T18 |
| clampToParentX | T25 |
| clampToParentY | T25 |
| clearMaxDrawHeight | T12b |
| clearStencilRect | T25 |
| drawTextWithBackground | T26/T36 |
| getAbsoluteX | T5 |
| getAbsoluteY | T5 |
| getClickedValue | T35 |
| getControls | T15 |
| getHeight | T4/T8 |
| getMaxDrawHeight | T12b |
| getParent | T15 |
| getPlayerContext | T27 |
| getRenderThisPlayerOnly | T27 |
| getScrollChildren | T6/T7 |
| getScrollHeight | T6/T7 |
| getScrollWithParent | T6/T7 |
| getTable | T35 |
| getUIName | T33 |
| getWidth | T4/T8 |
| getX | T4/T8 |
| getXScroll | T6/T7 |
| getXScrolled | T35 |
| getY | T4/T8 |
| getYScroll | T6/T7 |
| getYScrolled | T35 |
| ignoreHeightChange | T4/T8 |
| ignoreWidthChange | T4/T8 |
| isAlwaysOnTop | T17 |
| isAnchorBottom | T8 |
| isAnchorLeft | T8 |
| isAnchorRight | T8 |
| isAnchorTop | T8 |
| isBackMost | T17 |
| isCapture | I13 |
| isConsumeMouseEvents | I5/I9 |
| isDefaultDraw | T22 |
| isEnabled | T12 |
| isFollowGameWorld | T28 |
| isForceCursorVisible | I17 |
| isIgnoreLossControl | T29 |
| isKeyConsumed | I21 |
| isModalVisible | I13 |
| isMouseOver | I17 |
| isOverElement | T30/T32 |
| isPointOver | T30/T32 |
| isReallyVisible | T11 |
| isVisible | T10 |
| isWantExtraMouseEvents | I10 |
| isWantKeyEvents | I21 |
| onConsumeKeyPress | I21 |
| onConsumeKeyRelease | I21 |
| onConsumeKeyRepeat | I21 |
| onConsumeMouseButtonDown | I3 |
| onConsumeMouseButtonUp | I3 |
| onConsumeMouseMove | I14/I15 |
| onConsumeMouseWheel | I16 |
| onExtendMouseMoveOutside | I14/I15 |
| onKeyPress | I21 |
| onKeyRelease | I21 |
| onKeyRepeat | I21 |
| onMouseButtonDown | I10 |
| onMouseButtonDownOutside | I3 |
| onMouseButtonUpOutside | I3 |
| onMouseDown | I5 |
| onMouseMove | I14/I15 |
| onMouseMoveOutside | I14/I15 |
| onMouseUp | I6 |
| onMouseUpOutside | I8 |
| onMouseWheel | I16 |
| onResize | T8 |
| onRightMouseDown | I7 |
| onRightMouseUp | I7 |
| onresize | T35 |
| render | T23 |
| repaintStencilRect | T25 |
| resumeStencil | T25 |
| setAlwaysOnTop | T17 |
| setAnchorBottom | T8 |
| setAnchorLeft | T8 |
| setAnchorRight | T8 |
| setAnchorTop | T8 |
| setCapture | I13 |
| setClickedValue | T35 |
| setConsumeMouseEvents | I5/I9 |
| setControls | T35 |
| setDefaultDraw | T22 |
| setEnabled | T12 |
| setFollowGameWorld | T28 |
| setForceCursorVisible | I17 |
| setHeight | T4/T8 |
| setHeightOnly | T35 |
| setHeightSilent | T4/T8 |
| setIgnoreLossControl | T29 |
| setMaxDrawHeight | T12b |
| setParent | T15 |
| setPlayerContext | T27 |
| setRenderClippedChildren | T23 |
| setRenderThisPlayerOnly | T27 |
| setScrollChildren | T6/T7 |
| setScrollHeight | T6/T7 |
| setScrollWithParent | T6/T7 |
| setStencilCircle | T25 |
| setStencilRect | T25 |
| setTable | T35 |
| setUIName | T33 |
| setVisible | T10 |
| setWantExtraMouseEvents | I10 |
| setWantKeyEvents | I21 |
| setWidth | T4/T8 |
| setWidthOnly | T35 |
| setWidthSilent | T4/T8 |
| setX | T4/T8 |
| setXScroll | T6/T7 |
| setY | T4/T8 |
| setYScroll | T6/T7 |
| suspendStencil | T25 |
| update | T20 |

### UIManager (138 names; fields are listed the way the class table lists them)

| member | rule |
|---|---|
| AddUI | T13 |
| CloseContainers | T37 |
| CreateFBO | T37 |
| DEBUGGER_FPS | T37 |
| DoneTutorials | T37 |
| DrawTexture | T37 |
| FadeIn | W10 |
| FadeOut | W10 |
| MoodleUI | W9 |
| PickedTile | T38 |
| PickedTileLocal | T38 |
| ProgressBar | V3 |
| RemoveElement | T13 |
| UI | T37 |
| clearArrays | T13 |
| closeContainers | T37 |
| createTexture | T37 |
| debugBreakpoint | T37 |
| defaultthread | T37 |
| doTick | T21 |
| fadeAlpha | W10 |
| fadeBeforeUi | W10 |
| fadeInTime | W10 |
| fadeInTimeMax | W10 |
| fadingOut | W10 |
| getBlack | T37 |
| getBlinkAlpha | W13 |
| getClock | W9 |
| getDebugConsole | W9 |
| getDefaultThread | T37 |
| getDoneTutorials | T37 |
| getDoubleClickDist | I12 |
| getDoubleClickInterval | I12 |
| getFadeAlpha | W10 |
| getFadeInTime | W10 |
| getFadeInTimeMax | W10 |
| getLastAlpha | W10 |
| getLastMouseTexture | W6/W7 |
| getLastMouseX | I14 |
| getLastMouseY | I14 |
| getLastOffX | W9 |
| getLastOffY | W9 |
| getLastPicked | W1 |
| getMillisSinceLastRender | T21 |
| getMillisSinceLastUpdate | T21 |
| getModal | I20 |
| getMoodleUI | W9 |
| getMouseArrow | W6/W7 |
| getMouseAttack | W6/W7 |
| getMouseExamine | W6/W7 |
| getMouseGrab | W6/W7 |
| getPicked | T38 |
| getPickedTile | T38 |
| getPickedTileLocal | T38 |
| getProgressBar | V3 |
| getRightDownObject | T38 |
| getSecondsSinceLastRender | T21 |
| getSecondsSinceLastUpdate | T21 |
| getSpeedControls | W9 |
| getSyncedIconIndex | W13 |
| getTileFromMouse | T38 |
| getToolTip | W1 |
| getUI | T16/T13 |
| init | T37 |
| isDoubleClick | I12 |
| isFBOActive | T37 |
| isFadingOut | W10 |
| isForceCursorVisible | I17 |
| isModalVisible | I13 |
| isMouseOverInventory | T37 |
| isRendering | T37 |
| isShowLuaDebuggerOnError | T37 |
| isShowPausedMessage | W3 |
| isUpdating | T37 |
| isbFadeBeforeUI | W10 |
| lastAlpha | W10 |
| lastMouseX | I14 |
| lastMouseY | I14 |
| lastOffX | W9 |
| lastOffY | W9 |
| new | T37 |
| onKeyPress | I21 |
| onKeyRelease | I21 |
| onKeyRepeat | I21 |
| render | T22 |
| renderFadeOverlay | W10 |
| resetSyncedIconIndex | W13 |
| resize | W9 |
| setBlack | T37 |
| setClock | W9 |
| setDebugConsole | W9 |
| setDoneTutorials | T37 |
| setFadeAlpha | W10 |
| setFadeBeforeUI | W10 |
| setFadeInTime | W10 |
| setFadeInTimeMax | W10 |
| setFadeTime | W10 |
| setFadingOut | W10 |
| setLastAlpha | W10 |
| setLastMouseTexture | W6/W7 |
| setLastMouseX | I14 |
| setLastMouseY | I14 |
| setLastOffX | W9 |
| setLastOffY | W9 |
| setLastPicked | W1 |
| setModal | I20 |
| setMoodleUI | W9 |
| setMouseArrow | W6/W7 |
| setMouseAttack | W6/W7 |
| setMouseExamine | W6/W7 |
| setMouseGrab | W6/W7 |
| setPicked | T38 |
| setPickedTile | T38 |
| setPickedTileLocal | T38 |
| setPlayerInventory | T37 |
| setPlayerInventoryTooltip | T37 |
| setProgressBar | V3 |
| setRightDownObject | T38 |
| setShowLuaDebuggerOnError | T37 |
| setShowPausedMessage | W3 |
| setSpeedControls | W9 |
| setToolTip | W1 |
| setUI | T16/T13 |
| setVisibleAllUI | W9 |
| setbFadeBeforeUI | W10 |
| suspend | T37 |
| tableget | T37 |
| toTop | T18 |
| trySetProgressBarValue | V3 |
| uiRenderIntervalMS | T21 |
| uiRenderTimeMS | T21 |
| uiTextureContentsValid | T37 |
| uiUpdateIntervalMS | T21 |
| uiUpdateTimeMS | T21 |
| update | T19 |
| updateBeforeFadeOut | T13 |
| useUiFbo | T37 |
| visibleAllUi | W9 |

Final counts after oracle run s6-probes-20261108T051831Z-a65a3e (this spec's ledger rows): 18 verified, 16 partly measured, 7 source-only. Source-only rows are those the oracle host cannot reach (controllers, world tooltip objects, tutorial and follow-game-world elements, the captured pointer mode, engine-error paths, pixel cull constants, the inventory drag with a collapsed page) or that no probe observes yet; each row's reason is in the table above.
