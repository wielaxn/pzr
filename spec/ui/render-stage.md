# The interface in the frame: order of stages, frames, viewports, off-screen interface picture, cursor

Ledger ids: ui.stage.*
Tier: exact for the order of stages and the coordinate frames (a picture decides); statistical for nothing here
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/render-stage.md`

Oracle status: run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_B.py`) reproduced G7 (events and order of roots), G8, G9 (partly), G13 and a part of G5 and G12; every rule not
listed under "Oracle confirmation" is still source only (class E read). Related: [final-pass](../render/final-pass.md) (the world picture and the full-screen
pass; R-ui in `spec/QUESTIONS.md` answered the question "is the interface drawn after the final pass": yes), [drawing](drawing.md),
[scaling](scaling.md).

## Behaviour

A game frame is built in this order. (1) For every active player slot in order 0 to 3 a **world frame**: the world is drawn
into that player's off-screen picture (the viewport rectangle, see S5). (2) One **full-screen pass** (final pass) puts the
players' pictures on the screen with the colour curve of final-pass F1 and F2. (3) For every active player a **floating text
frame** in that player's viewport: interface elements that follow the world, the action progress bar, world and iso markers,
batched overhead text, chat balloons. (4) One **interface frame** over the whole screen: deferred text from the world, the
root interface elements in list order with the events `OnPreUIDraw` before and `OnPostUIDraw` after, the radio overlay, debug
displays, the fade overlays. (5) The finished interface picture is laid over the screen (if drawn off-screen), then the software
mouse cursor if enabled. Everything of stages 3 to 5 is therefore **not** touched by the final pass: its colours are exactly the
colours Lua asked for (up to the quantisation of drawing D8).

## Inputs

Number of active players (1 to 4), the screen size, the option `uiRenderOffscreen` and `uiRenderFPS`, the option
`lockCursorToWindow`, the list of root elements and their flags (visible, enabled, follows the world, ignore loss of control,
default draw, render this player only), the fade state, the pause state.

## Outputs

The picture. Events fired inside the stages (G9).

## Rules

G1. **Order.** world frames (player 0..3) -> final pass -> floating text frames (player 0..3) -> interface frame -> off-screen
    interface picture over the screen -> software cursor -> debug overlay. Only the world frames are affected by the final pass.
    Source: class E (source only); probe B_render_order (colour of a rectangle drawn in each stage at the same place: the world-stage
    one is changed by the curve of final-pass F1, the others are exact).
G2. **World-frame draws from Lua.** The event `OnPostRender` fires at the end of each player's world frame, after the world has
    been drawn and before that frame is closed. Draws made then (renderer calls; element draws are not meaningful there) land in
    the **world picture**, so they pass through the final pass (and are placed in world-frame coordinates, G4). Source: class E
    (source only); probe B_render_order.
G3. **Floating text frame (per player).** Coordinates are relative to the player's viewport: the origin (0, 0) is the top-left of
    that player's rectangle and the extent is the rectangle's width and height (the frame uses an orthographic mapping 0..width,
    0..height with y downward and zoom 1, regardless of the world zoom). The viewport and the scissor are set to the player's
    rectangle, so **nothing drawn in this frame leaves the rectangle**. Contents in order: the root elements that follow the
    world and are not action progress bars, are visible, and whose "render this player only" is -1 or this player; the player's
    action progress bar if visible; world markers; iso markers; the batched text objects added for this player (`AddBatchedDraw`);
    chat balloons for this player. Alpha test and depth test are off in this frame. These elements are **not** drawn in the
    interface frame. Source: class E (source only); probe B_split_viewport.
G4. **World frame coordinates.** Per player the world frame uses the screen size and the player's zoom (an orthographic mapping
    of size window width times zoom by window height times zoom; halved per axis when split); out of scope here (see
    [projection](../render/projection.md)).
G5. **Viewport rectangles.** With one player the rectangle is the whole screen. With two players: player 0 the left half, player 1 the
    right half, full height; the half width is the screen width divided by 2 (integer division). With three or four players the
    screen is in quarters: players 0 and 1 on top, 2 and 3 below, left/right by the player's parity; the half sizes are the
    integer halves. `getPlayerScreenLeft/Top/Width/Height(player)` return the left, top, width and height of the rectangle as
    those integers: left is 0 for players 0 and 2, `width/2` for 1 and 3; top is 0 for players 0 and 1, `height/2` for 2 and 3;
    width is the full width for one player, half otherwise; height is the full height for one or two players, half for three or
    four. With three players the fourth quarter is empty. Source: class E (source only); probe B_split_viewport (readable
    getters for the 1 player case in the stock client).
G6. **Interface frame.** Orthographic mapping 0..screen width, 0..screen height with y downward and zoom 1 over the whole
    screen (viewport = the window, no scissor), the clip depth (drawing D30) set to zero at the start (the clip itself is not cleared: an unpaired set from an earlier frame stays on, drawing D30). It
    does not depend on the number of players or on the world zoom. The built-in screen-size dependent widgets are repositioned
    (scaling S9) at the start of the frame. Source: class E (source only).
G7. **Inside the interface frame, in order.**
    1. Deferred centred text added from the world with `DrawStringCentreDefered` (drawn centred, then the list is emptied).
    2. The sky box overlay draw call of the world, if any (not specified).
    3. Interface manager: the "transition" objects are advanced; the event `OnPreUIDraw` fires (only on the main Lua thread);
       if the global fade is set to come **before** the interface, the full-screen fade rectangle is drawn; the per-player fade
       rectangles with the same "before" flag are drawn; then each root element in list order is rendered, skipping an element
       that follows the world (G3), an element whose "default draw" flag is off, and, while a tutorial holds the player's
       control, any element that does not have "ignore loss of control" set; an exception inside one root's render is logged
       and the next root is rendered.
    4. The tooltip object is rendered once more by an explicit call after the roots.
    5. If the game is paused, the "paused message" is enabled, no visible modal dialog is up and the interface is visible: a box
       and the text `getText("IGUI_GamePaused")` (G10).
    6. The global fade rectangle if it comes **after** the interface (the default), then the per-player fades with the
       "after" flag.
    7. The event `OnPostUIDraw` fires.
    Then the radio overlay, the item/corpse atlas debug draws, the frame-time graph (if toggled), the `OnSleepingTick`
    event for sleeping players (an event, nothing drawn), the mod-list overlay, the joypad overlay. Source: class E
    (source only); probe B_render_order.
G8. **Raising and lowering roots.** Per update the root list is reordered: tooltip objects go last; "always on top" elements and
    elements asked to come to the top go last (in their current relative order); "back most" elements go first; elements that
    follow the world are put first (they are skipped in the interface frame anyway). A root with a parent is removed from the
    list as an error. Source: class E (source only).
G9. **Events in the stages.** `OnPostRender` (end of each player's world frame, G2), `OnPreUIDraw` and `OnPostUIDraw` (interface
    frame, G7), `OnRenderTick` (once per frame **after** the whole frame has been built, if render events are enabled; draws
    made from it **do not appear in the screenshot** (measured: a rectangle drawn in the handler at (80,300) leaves the background unchanged in all 14 frames; the handler ran 14 times); whether they are drawn off
    screen or discarded is not known), `OnResolutionChange` (scaling
    S2). Draw calls made from update ticks or other events outside these (for example `OnTick`, `OnKeyPressed`) append to the
    list that the **next frame start throws away**; they never reach the screen. Source: class E (source only); probe B_render_order.
G10. **The "paused" box.** Width = measured width of the translated text in the Small font + 32; height = the Small font's line height
    times 1.5, rounded up; left = screen width / 2 - width / 2 and top = screen height / 6 - height / 2 (integer divisions); black at
    alpha 0.75; then the text centred at x = screen width / 2, y = screen height / 6 - line height / 2 in white. Source: class E
    (source only).
G11. **Fade overlay.** The global fade value is the remaining fade time divided by the fade length (inverted when fading out), starting at 1. `FadeIn(s)` sets
    the maximum to `cut(s * 30 * (frame lock / 30))` ticks and the time to the maximum; the time falls by one per interface
    update tick. While the value is above 0 and a camera character exists, a black rectangle with that alpha covers the whole
    screen (the sprite named `black`). Per-player fades are the same but over the player's rectangle. When a game starts
    the global fade is `FadeIn(0.35)` with the "before" flag off. Source: class E (source only); probe B_render_order (not
    timed).
G12. **Off-screen interface picture** (option `uiRenderOffscreen`, default true; graphics support needed; off in safe mode). The
    interface frame is drawn into a screen-sized picture instead of the screen. The picture is redrawn only when an accumulator
    reaches the interval: each frame the accumulator grows by the "thirty-frame multiplier" of the game time (about
    `30 / current frames per second`) and the picture is redrawn when it is at least `30 / uiRenderFPS` (the option
    `uiRenderFPS`, 10 to 120, default 60); after a redraw the accumulator keeps its remainder. Frames that do not redraw show the
    previous picture (so animation of the interface runs at most at `uiRenderFPS`; this is visible only when the game's frame rate
    exceeds it). The picture is laid over the world by one full-screen quad (flipped vertically) with the "premultiplied over" blend
    (D9). The picture is also not drawn this way in the loading screens, the main menu, the logo screens, game exit and the
    editor states (the flag is off there). Source: class E (source only); probe B_ui_offscreen (a counter drawn by a panel
    shows how often the panel's render callback runs).
G13. **Software cursor.** With the option `lockCursorToWindow` on, the engine draws the cursor image `media/ui/cursor_white.png` itself, after the
    interface picture, at `(mouse x - 1, mouse y - 1)` at its own size, white, alpha 1, if the cursor is visible and the image is
    loaded. With the option off the operating system's cursor is shown and nothing is drawn. Source: class E (source only); probe
    B_cursor_shot.
G14. **After the interface.** Debug overlay (debug builds only) after the cursor. Not specified.
G15. **Other states** (main menu, loading, character creation screens): the same functions with the world frame empty; the menu's
    interface is the same interface frame (G6, G7) drawn with the off-screen picture off. Source: class E (source only).
G16. **Screenshot.** A screenshot reads the finished back buffer after G13; with the cursor option off it contains no cursor.
    Source: class E (source only).

## Quirks

Q-doubletooltip: the tooltip object is drawn by the roots loop (it is a root) and again by G7.4; whether this draws the tooltip twice
is not known (probe B_render_order cannot tell because both draws are identical; see questions).

## Ranges and edge cases

* No active player (menu): no world frames, the final pass is skipped when nothing was drawn, the interface frame runs.
* A draw that would be outside the player rectangle in G3 is clipped by the scissor, not by the engine's skip rules.
* An exception in an element's render (a Lua error) is caught per element and logged; other elements still render. Lua errors
  count in the harness (probe rule).
* `uiRenderFPS` above the frame rate: no effect. Below: the interface looks choppy; its input handling is not affected.

## Randomness

None.

## Lua-visible API

`getPlayerScreenLeft(player)`, `getPlayerScreenTop(player)`, `getPlayerScreenWidth(player)`, `getPlayerScreenHeight(player)`,
`getNumActivePlayers()`, `getCore():getOptionUIFBO()`, `getCore():setOptionUIFBO(bool)`, `getCore():getOptionUIRenderFPS()`,
`getCore():setOptionUIRenderFPS(n)`, `getCore():getOffscreenWidth(player)`, `getCore():getOffscreenHeight(player)`,
`getCore():getOptionLockCursorToWindow()`, `Events.OnPreUIDraw`, `Events.OnPostUIDraw`, `Events.OnPostRender`,
`Events.OnRenderTick`, `Events.OnResolutionChange`, `UIManager.setFadeBeforeUI`, `UIManager.FadeIn/FadeOut`, `UIManager.getFadeAlpha`,
`UIManager.setShowPausedMessage`, `UIManager.setVisibleAllUI`, `TextManager:DrawStringCentreDefered`, `TextDrawObject:AddBatchedDraw`,
`getRenderer()`.

## Harness

`ui_stage` (none yet): compare the order of rectangles from `B_render_order.lua` (world-stage rectangle through the final pass,
floating-text-stage rectangle, root element rectangle, `OnPreUIDraw`/`OnPostUIDraw` rectangles, always-on-top element, cursor
rectangle) on a flat background; and `B_ui_offscreen.lua` for the redraw interval.

## Examined / not examined

Examined: the frame function of the in-game state, the interface manager's render, the interface frame start and end, the
text-frame viewport code, the off-screen interface picture code, the cursor draw, the fade code. Not examined: the exact
render-thread ordering (the draw lists are built on the main thread and executed on the render thread; only the logical order is
specified), multi-player (split-screen) use of `OnPostRender`, the loading-screen draw code, the editor states, the tutorial
steal-control rule beyond G7.3, joypad overlays, the exact point where `OnRenderTick` draws land.

## Oracle confirmation

Run `s1-probes-20261108T041734Z-fdcc77`, checker `tests/oracle/ui/check_B.py`.

Confirmed: G7 (`OnPreUIDraw` and `OnPostUIDraw` each fired 14 times in 14 interface frames; a rectangle drawn in `OnPostUIDraw` lies on top of every root; a rectangle drawn in `OnPreUIDraw` is covered by the first root); G8 and the list order
rules (roots A, B, C added in that order overlap in that order; an always-on-top root is above them; a back-most root is put in front of the full-screen root added earlier and is hidden behind it; `bringToTop` moves a root last); G9 (a draw made
in `OnRenderTick` is not visible; `OnTick` did not fire at all in the menu context); G13 (with `lockCursorToWindow` off the pointer picture is absent from the frame; after `setOptionLockCursorToWindow(true)` the 32 by 32 hand picture appears at the pointer: 211 light
pixels near the pointer against 12); G5 for one active player (`getPlayerScreenLeft/Top/Width/Height(p)` for p = 0..3 are `0,0,1280,720`, `640,0,1280,720`, `0,360,1280,720`, `640,360,1280,720`: left is half the width for players 1 and 3 and top is half the height for
players 2 and 3 even when only one player exists; width and height stay the full screen); G12 in part (at about 60 frames per second and `uiRenderFPS` 60 the panel's render ran in 119 of 120 frames); G6 in part (the interface frame covers the whole 1280 by 720 window).

Not observed (source only): G1 to G4 (the menu context has no world frame and no final pass; in the world context with one player the follow-the-world element and an ordinary root both drew, so the floating-text frame cannot be told from the interface frame
with one player: needs two players); G5 with more than one player; G10 (paused box), G11 (fades), G14 to G16; G12 throttling (probe `B_ui_offscreen_10.lua` written: rate 10, 30 and the off-screen picture off); the question whether the tooltip object is drawn twice (G7.4 and
Q-doubletooltip) needs a shown tooltip.

## Cross-check with the call traces of real screens (round 3)

The six traces of `.local/ui/s3-census-20261108T043843Z-ed5c15` (menu, HUD, inventory, tooltip, crafting, context menu) confirm G7.3 and G8 as far as roots and callbacks are concerned: roots render in list order and each root's callbacks run as `prerender`, children, `render` (drawing D39); the crafting trace shows the roots in this order: `ISInventoryPage` (twice in the HUD trace: two pages), `ISButtonPrompt`, a plain `ISUIElement`, `ISCharacterInfoWindow` (a window with its tab panel), `ISHotbar`, `WaterMarkUI`, then the later windows. The traces do not exercise the floating-text frame (G3), the paused box (G10), the fades (G11) or handlers of `OnPreUIDraw`/`OnPostUIDraw` (no draw is attributed to them in the traces). Nothing in the traces contradicts G1 to G13.

## Oracle confirmation, second run

Run `s4-probes-20261108T044532Z-b38ed1`. G12 confirmed: with the off-screen interface picture on, the panel's render callback ran **20 times in 120 frames at `uiRenderFPS` 10, 60 times at `uiRenderFPS` 30 and 119 times with the picture off** (frame rate 59 to 60, 120 frames is about 2 seconds): the interface is redrawn `uiRenderFPS` times per second, as in the rule. G13: with the first run's result still standing; in this run the pointer picture did not appear with the option on because an earlier probe of the series had cleared the pointer-visible flag (the rule says the picture is drawn only when the pointer is visible): consistent with G13, not an independent confirmation; the probe now sets the flag first.

## Oracle confirmation, series 5 (round 4)

Run `s5-probes-20261108T050658Z-7998f0`. G13 confirmed independently: with the pointer-visible flag set first, the pointer picture is absent with `lockCursorToWindow` off (12 light pixels near the pointer) and present with it on (210). G6 corrected as in the text above (clip persistence, drawing D30).

## Final counts (after series 6)

Ledger rows of this spec (`.local/ui-work/ledger-B.tsv`): 12 rows, 4 verified by the oracle (`tests/oracle/ui/check_B.py`), 4 partly observed, 4 still source only. The rules that stay source only are those listed as "Not observed" in the Oracle confirmation sections above; the reason for each is a missing fixture (no world frame, one player, no save, no resize inside a run), a probe that has to be rerun, or a quantity that Lua cannot read or a picture cannot show.
