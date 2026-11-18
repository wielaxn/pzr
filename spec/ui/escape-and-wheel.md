# The Escape key and the mouse wheel in a played game (measured)

Measured by the stock client in its own solo world (UI oracle, `tools/oracle/ui_oracle.py`, silenced, scratch profile) with the probes
`tests/oracle/ui/probes/CL_cleanup.lua`, `CL_cleanup6.lua` to `CL_cleanup11.lua` (2026-11-15). The stock rows are kept in
`.local/golden/ui_cleanup/` (not in the repository). Answers `render.camera.wheel.consume.001` for the elements of a played game.

## The wheel

EW1. **The camera zoom is the wheel's unless an interface element takes the turn.** Two notches up with the pointer over each place, at the stock's resting
zoom 1, gave the zoom after settling (0.5 means the camera zoomed, 1 means an element took the wheel):

| Pointer over | Zoom after | Zoomed |
|---|---|---|
| the bare view | 0.5 | yes |
| the character window (open at the start) | 0.5 | yes |
| the inventory page and the loot page while collapsed (the header bars) | 0.5 | yes |
| the hotbar, the equipped-item column, the clock | 0.5 | yes |
| the inventory page and the loot page pinned open (their pin buttons clicked) | 1 | no |
| a context menu | 1 | no |
| the Escape menu, in its middle and at its corner | 0.5 | yes |

`OnMouseWheel` fired for every notch in every case (value 1 for a notch up). So the wheel zooms while the Escape menu is open: the menu's full-screen
screen element does not take it. The pages and menus take it by their own `onMouseWheel` answering true (they scroll by it); a collapsed page does not.

EW2. **The in-game menu does not stop the zoom.** The measured stock zooms with the Escape menu open (`escape_menu_centre`, `escape_menu_corner`).
The owner's report that ours zooms there is therefore the stock's behaviour; a rule that the Escape menu blocks the wheel is not the stock's (open
question for the owner, queue: ESC-WHEEL). **Decided 2026-11-17:** the owner wants no zoom over any interface element or the Escape menu, so our player profile does not match this row on purpose: the extension `extra-no-wheel-zoom-over-interface` (registry Q346; on in `faithful-cosmetic` and `clean`, off in `faithful`, which keeps EW1 and EW2 as measured).

## The Escape key

EW3. **Escape toggles the in-game menu, strictly.** Starting at the played game: after 1 press only the menu screen is shown and the whole HUD is hidden (the two
inventory pages, the button prompt, the character window, the equipped-item column, the hotbar, the watermark); after 2 presses the start's HUD is back and
nothing else; after 3 presses the menu again; after 5 more presses (8 in all) and after 20 more (28) the HUD, and the same after four Escape presses with
Tab, space and Enter between them (the other keys change nothing shown). No other window or panel appears at any count. Spaced by about three frames (the probe
mod's key: down, two frames, up).

EW4. **What one press does** (ordered calls, `CL_cleanup8`): the handler visits every root element of the manager's list; for each visible one it asks the
element's printed text (`toString`) and hides it, then calls `UIManager.setVisibleAllUI`, makes the menu screen visible and adds it to the manager. The
second press asks the printed text of every element again, shows those it hid, removes the menu screen and calls `setVisibleAllUI` again. The printed texts are
what tell the elements apart, so an element must print a text of its own.

EW5. **The Escape menu hides the moodle panels, and the hotbar follows them.** `UIManager.setVisibleAllUI(false)` hides the moodle panel (and the speed
controls); `true` shows them again. The hotbar's own update (it ran every frame in both states, as every root's does: an invisible element is still updated,
element-tree T10) asks `UIManager.getMoodleUI(0):isVisible()` among its calls and sets its own shown state from the answer: true before the press, false
with the menu open (`CL_cleanup9`), which is why the hotbar is hidden with the rest of the HUD. Update counts of the roots in 30 frames were equal in the three states
(normal, hotbar hidden by itself, menu open: 5 each, the inventory pages 10; `CL_cleanup11`).
