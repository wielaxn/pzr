# Camera: follow, pan, zoom, viewport and everything that depends on them

Ledger ids: `camera.*` in `spec/ledger/camera.tsv` (one row per behaviour; each row's notes name the rule letters below: O frame order, F follow, P pan, Z zoom, V viewport, K camera-dependent drawing, L Lua, N absences)
Tier: exact for the offsets, the zoom list, the zoom steps, the pan targets and rates (all measured on the stock client, per frame);
source only where a rule is marked so (vehicles, joypad, split screen, several consumers; each says why it could not be observed)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/render/camera.md`. Companions: [projection](projection.md) (world to screen, C1 to C5 and Z1 to Z2
there are refined here, not repeated), [final-pass](final-pass.md) (how the zoomed picture reaches the window), [visibility](visibility.md),
[cutaway](cutaway.md) (what is shown above the camera's level), [vision](vision.md); the player's speeds are in
[client-rates](../sim/client-rates.md) and the summary table in [movement-combat](../sim/movement-combat.md) (rule M4).

**Status of the oracle evidence (2026-11-07).** Every rule marked oracle was reproduced by the suite `tests/oracle/camera/suite.lua` in one session of the stock client (run `camsuite3`: 14 scripts, 47,800 updates, every frame traced
at four events; the runner reported VALID with 0 Lua errors of our mods; golden `.local/golden/camera/camsuite3/`, not committed) and checked by `tests/oracle/camera/check_all.py`. An earlier exploration session (`camexplore-camx1`, REPL)
found the rules; its numbers agree with the suite's. Nothing in the rules was taken from the source without being marked **source only** or **source** where no oracle row is named.

**Addendum 2026-11-08 (spec writer, class E read: yes; owner report "the way the panning camera behaves is slightly wrong in our client").** Our client's pan was compared with the original's pan code in behaviour, rule by rule, and our pan was run on a hidden display
against the model of P3 to P4 (16 pointer directions, walking with the aim button held). The pan law itself is the same in both (per-frame pan equal to the model within 1 unit in all 16 legs of ours). The differences found are three input-side rules, written
below as P3a (the right button needs a hold before it aims), P10 (the pointer the game reads: one pixel up, cut to whole pixels, kept inside the window) and P2a (the leftover of the return to the centre); the order and time base of the frame (O1, O2, P3) were
already right in ours. Evidence for P3a is the existing run `camsuite3`; the walking legs (`tests/oracle/camera/walkpan.lua`) are listed with their result in "Harness".

This spec was asked for as a complete port target: "1:1 parity". It therefore starts with an inventory of every input, state variable,
setting and behaviour of the camera that the research found, says for each where it is specified, and ends with the list of things that
the stock camera does **not** do (so that nobody adds them by mistake) and the list of what could not be observed.

## Behaviour in one page

The stock camera is a plain follow camera with two smoothed extras. Every frame the view is centred on the local player's exact position
(no easing, no lead, no look-ahead, no shake, no clamp at the map edge). On top of the centre sits a **pan offset**: while the player
aims with the mouse (aim key or right mouse button) and the mouse is near the edge of the window, or while a pan key is held, or while
driving fast with the option on, the view slides toward the mouse or the travel direction, at a rate that depends on the zoom and the
frame time, and slides back when the input stops. The **zoom** is a list of fixed levels; a mouse wheel notch or a key press moves the
target one level and the shown zoom walks to it at a fixed speed in zoom units per second. An optional **automatic zoom** picks the
target itself (zoomed out in the open, zoomed in indoors or when a zombie hunts the player). The picture is an off-screen buffer of the
window size times the zoom, drawn into the window one to one; split screen gives each player a quarter or half of the window and its
own camera, pan and zoom. Everything the camera draws, hides, loads or picks follows from five numbers per player: the two offsets,
the zoom, the pan and the camera's level.

## Terms and units

- `W`, `H`: the window size in pixels (`getCore():getScreenWidth()` and `getScreenHeight()`); `vw`, `vh`: the player's viewport (the whole window for
  one player, see V2); `Z`: the zoom factor **as the game reports it** (`getCore():getZoom(p)`, the display zoom of Z9; bigger means more world shown).
  `ow = int(vw * Z)`, `oh = int(vh * Z)`: the off-screen picture size in world units ("zoomed units": the unit of projection.md C1).
- The player's position `(px, py, pz)` in tiles; `camZ` the camera's level (F4). `dt`: the frame time in seconds (1/60 at the default cap). `m`: the
  frame multiplier the game keeps, measured `m = 48 * dt` (0.8 at 60 Hz, 1.6 at 30 Hz, 0.3333 at 144 Hz; Z3). "Update" is one client update, one per frame at
  every game speed (O1).
- "Pan" is the pan offset `(rx, ry)` in zoomed units; the value any reader gets is the integer part toward zero (P2).
- Rule sources: **oracle** names the checker in `tests/oracle/camera/` and the run; **source** means read in the decompiled game and not reproduced.

## Inventory

The list below is what the research found. Each line has the rule that specifies it; "none" is a stated absence (see N).

State, per local player unless said: camera offsets (F1); pan offset and its fractional part (P2); the previous offsets kept for the interface (F7); zoom
shown, zoom target, automatic-zoom flag (Z3, Z4); the viewport (V2); the camera's level and the "climbing" flag that raises it (F4); the time of the previous
camera update, used by every pan rate (P3); in a vehicle, the smoothed heading (P7). Global: the zoom list and the zoom switch (Z1, Z6); the window size
and the size at world load (Z9); the two fixed constants `playerOffsetX = 0`, `playerOffsetY = -56` (F6).

Inputs: the character's x, y, z (F1); mouse position and the aim input (P3); the pan key (P4); the wheel and the two zoom keys (Z7); the pause state
(O3, P5, Z7); the joypad right stick and RB (P6); the vehicle's speed and heading (P7); indoors/outdoors, running, sprinting, a hunting zombie (Z4);
the character's render offset (F5); window resize (Z8, Z9).

Settings (options file keys, `options.ini`): `zoom` (Z6), `zoomLevels2x` (Z1), `autozoom` (four flags, Z4), `panCameraWhileAiming` (P3),
`panCameraWhileDriving` (P7), `reticleCameraZoom` (K9), `width`, `height`, `fullScreen`, `borderless` (Z9), `frameRate`, `vsync` (O1, Z3),
`screenFilter` (K11). The key bindings `PanCamera` (unbound), `Zoom in` ("="), `Zoom out` ("-") are in `keysB42.ini` (P4, Z7).

Behaviours found: follow (F), pan (P), zoom (Z), viewport and split screen (V), what the camera decides to draw, load, pick, cull (K),
Lua-visible surface (L), frame order and pause (O), absences (N).

## Frame order (O)

O1. One client update and one draw happen per frame, at every game speed (normal, x2, x3 and wait; the speed raises the game clock multiplier, not the
    number of updates). The frame order is: player update (Lua event `OnPlayerUpdate`), the rest of the world update and the player's movement
    (`OnTick`), the zoom step, the recentring, the world draw (`OnPostRender`), the end of the frame (`OnRenderTick`). The cycle seen in the order of
    these events was `tick`, `post`, `render`, `pupd` in all 10,356 successive pairs of the suite. Source: oracle, the order of 4 events in every frame of the suite
    (`check_follow.py`, column `event`); the frame cap is changed with `getCore():setFramerate(index)`.
O2. **The camera is recentred after the tick event, so a reader at the tick event sees the offsets of the position from before the move.** In one frame the player's update event
    (`OnPlayerUpdate`) fires first and the player then moves; at `OnTick` (after the movement) the offsets still belong to the position the player had **before** the move; after `OnTick` the zoom
    steps and the camera is recentred on the **current** position; the draw events (`OnPostRender`, `OnRenderTick`), the picture, the next frame's interface update and the next `OnPlayerUpdate` all
    see the offsets of that current position. Measured over the ten walk, run, sprint and sneak legs of the suite (292 to 343 frames each): at `OnPostRender`, `OnRenderTick` and `OnPlayerUpdate` the offsets are within one unit of F1 of the
    player's position at that moment in every frame (equal to the double-precision formula in 271 to 333 of them, the rest one unit apart by 32-bit rounding); at `OnTick` they equal F1 of the previous tick's position in the same counts and F1 of the
    current position in only 55 to 98 frames (the frames in which the player had barely moved), at most 10 units away. The pan is the exception: its value at `OnTick` is the one computed in that update. Source: oracle,
    `check_follow.py` (the 32 lines for the eight `f_*` legs). Consequence for a port: recompute the offsets from the current position when the frame is drawn, and let a script that reads the
    camera at `OnTick` read the previous value (render.camera.owner.lagreaders.001).
O3. **A paused game** (game speed 0) runs no update (no `OnTick`, no `OnPlayerUpdate`) but still draws: the recentring and the zoom step continue, the pan
    keeps moving (P5 says which pans), and the interface keeps running. Scripts driven by `OnTick` stall while the game is paused. Source: oracle, the
    run of `pause.lua` driven by the draw event (`pa_*` tags).
O4. Game speed does not change any camera rate: the zoom step per update at x1, x2 and x3 is the same (0.024 at 60 Hz in 20 of 22 steps of a one-level move out and back; the other two are the 0.01 remainder that lands on the target), the frame multiplier stayed
    0.7983 to 0.8013 at all three, and the speed read back was 1, 2 and 3. (One step of the exploration run at x2 read 0.0232 to 0.0244; the suite did not repeat it.) Source: oracle, `rates.lua` tags `zr_speed2`, `zr_speed3`, `check_zoom.py`.
O5. The camera of each local player is updated in that player's own update; when the game is paused all existing players' cameras are updated by the
    paused loop. After all players have died the camera keeps updating (game speed forced to 1), see F10. Source only (split screen and dead-player loops).

## Follow (F)

F1. **Offsets.** For the followed player, with `camZ` from F4 and `charOff` the character's render offset (F5):
    `offX = 64 (px - py) - ow / 2` and `offY = 32 (px + py) - 192 camZ - oh / 2 - 1.5 charOff - 56`, then the shown offset is the integer part toward zero
    of `off + pan` (P2), in zoomed units. This is projection.md C1 with `ow = int(vw * Z)`; with the whole window and a whole-number `W * Z` the two are the same. Source:
    oracle, `check_follow.py`: draw-time rows equal F1 within one unit of float rounding in every leg (walking, running, sprinting, zooming in and out, up the stairs,
    after a teleport; 15,454 draw-time rows of the exploration run, every one within 1 unit; 15,348 exact with the integer `ow` and float32 arithmetic against 15,336 with the plain `W Z / 2` of C1, the rest 1 unit apart: the game keeps
    positions and offsets as 32-bit floats, so an exact match needs 32-bit arithmetic in the order written); source for the integer `ow`.
F2. **No easing, no lag at draw time.** The followed position is the exact (fractional) position of the player; the offsets change in the frame in which the
    player moves, by exactly the formula (a sprint moves the offsets by up to 6 units per frame at 60 Hz). There is no catching-up curve, no look-ahead in the
    travel direction and no lead while moving: walking, running and sprinting at full speed leave the pan at 0 (`rx = ry = 0` in every row of the eight legs).
    The source keeps a dead 1/15 easing term that is always zero. Source: oracle, `f_*` legs.
F3. **Level changes, falls and teleports are followed at once.** On stairs the camera follows the player's continuous height (z rose 0.065 to 1.0 over the stairs
    and the offset followed within one unit, `s_stairs`); a teleport of 40 tiles in one update moves the offsets to the new place in the very next draw (the first
    draw after the jump; the tick row of the jump still shows the old place, O2); a fall follows the continuous z. There is no snap animation, fade or easing in the
    camera for any of these. Source: oracle (`t_teleport`, `s_stairs`); falls source only.
F4. **Camera level.** Normally `camZ = pz`. While the player climbs a rope or a ladder (the two climbing states) the camera level is `pz + 0.6`, switched instantly at
    the start and the end of the state (a 115.2 unit step; measured 116, 1 unit of rounding): the character is drawn 115.2 units lower and the level the cutaway
    logic treats as the player's level is `floor(camZ)`, which flips to the level above once `frac(pz) >= 0.4`. In a vehicle `camZ` is the **vehicle body's height**
    (in levels), not the character's z, while x and y stay the character's own (the seat). A car on flat ground at rest gave 0.109 to 0.115 levels above the player's z
    (21 to 22 units, `drive.lua` `d_enter_idle`, two runs), and **getting out of the car and in again moved the camera's level by that step at once**: implied level 0.111 in the car, 0.002 (zero within rounding) one frame after getting out,
    0.111 again after getting in (`d_exit_enter`). The vehicle's height while driving over bumps is source only. Source: oracle for
    the head offset (`p:setHeadCameraZ(true)`, `m_headz`: -116 in offY) and for the car at rest; source for the states that set it and for driving.
F5. **The character's render offset** (`player:getOffsetY()`, 0 for every character in stock play) moves the camera by `-1.5` times its value: set to 10 the
    vertical offset changed by -15, set to -20 by +30 (the horizontal offset did not change). The stock game never sets it (the only code that does is never called), so the term is 0.
    Source: oracle (`m_offsety10`, `m_offsety_m20`).
F6. Fixed constants: the vertical camera constant is -56 units (`IsoCamera.playerOffsetY`, readable from Lua, measured -56) and the horizontal one is 0 (`playerOffsetX`).
    Their effect is the "feet 56 units below the centre" of projection.md C3. Source: oracle (the -56 in every F1 check).
F7. **Previous offsets.** `IsoCamera.getLastOffX()` and `getLastOffY()` return the camera's offsets as they were at the start of the previous frame's interface update
    (plus the pan); they equal the current offsets at the update events and differ by the one frame's movement at the draw events (a lag of 2 to 3 units while walking).
    Used by nothing in the shipped Lua. Source: oracle (`lx` against `ox` in the `f_*` rows).
F8. **Body states do not move the camera.** Sneaking, sitting on the ground and sleeping gave exactly F1 (`m_sneak`, `m_sit`, `m_asleep`; the flags were set from
    Lua, the animation may not have been reached for sleep); crawling, lying, sprinting, being carried, falling down and getting up add no term in the source
    either. The camera only follows position, camera level and the render offset F5. Source: oracle for sneak and sit and sleep flags; source for the rest.
F9. **Which character is followed.** The camera follows the local player of its index. The game sets the camera character to the local player again at several
    points of every frame (update, post-update, draw), so setting another character with `IsoCamera.setCameraCharacter` from Lua has no effect: a zombie set as the camera character left the offsets at F1 of the player in all 80 frames that followed (deviation 0) and
    `IsoCamera.getCameraCharacter()` returned the player again within 60 updates (`m_camchar`).
    `IsoCamera.SetCharacterToFollow` does nothing in a multiplayer client. The debug follow-cycling (debug builds, key bound in debug) and the click-to-follow in debug are
    overwritten the next frame. Source: oracle (`m_camchar`); source for the rest.
F10. **Death.** When the player dies the dead player stays the camera's character at the place of death (the body is made at the same place), the camera keeps updating
    each frame with game speed forced to 1, the zoom and the pan keep their rules, and the death screen is Lua-only (no camera call). Nothing follows the killer or the
    corpse. After reanimation the zombie made from the body is not followed. Measured (`x_death`, 870 frames after the player was killed with the god mode off): the offsets kept following the dead player's own position to within one unit (the body
    settled from 10628.50 to 10628.24 in x), no pan, no jump; a zoom scroll made after death was carried out (target 0.75 to 1.0, shown zoom followed); the killed player stayed `isDead()`. The death screen, reanimation and the killer are source only.
F11. **Joining and leaving (split screen), teleport on connect, player index switch:** each player has its own camera object; the viewports of V2 change at once when the
    player count changes and the offsets are recomputed in that frame (no easing). `setActivePlayer` switches which camera the no-argument Lua functions read. Source only.
F12. **Debug and server tools** (not part of a stock client): the debug chunk and global-object states drag the camera by an extra offset in tiles added to the followed
    position (always 0 in stock play); the server GUI follows the first connected player with the same formula but ignores the climbing and vehicle levels. Source only.
F13. Nothing clamps the camera at the edge of the loaded area or the map, nothing limits how far the pan can take it except the pan targets (P3 to P7). The chunks around
    the **player** (not the camera) are the ones loaded (K5). Source: source; oracle for pan limits.

## Pan (P)

P1. **Which pan is active** (checked every update, first match wins, for the player's index; all other cases return to the centre):
    (1) the vehicle pan, if `panCameraWhileDriving` is on, the player is in a vehicle (driver or passenger) and the vehicle's speed is above 1 km/h (forward only);
    (2) a joypad pan, if the player has a joypad bound (a joypad player never uses the mouse branches below);
    (3) the pan key, for player 0, when the player is not blocked from moving and the key `PanCamera` is down;
    (4) the aim pan, for player 0, when `panCameraWhileAiming` is on, the game speed is above 0 and the player is aiming (P3) and not dead and the mouse is not over the inventory
        window; with a joypad player, never;
    (5) otherwise: return to the centre (P2).
    Source: oracle for (3) over (4) (`pa_both`: pan 1245 of the pan key's 1281, against the aim pan's 1295 at 240 frames, k = 0.0143 gives 1241 against 1255), for (4) off when paused or when the option is off
    (`pa_aim_paused`, `a_off_right600`), for (5); source for (1) and (2) and their order.
P2. **The pan is an integer.** The pan has a fractional state per axis; the value added to the offsets, returned by `IsoCamera.getRightClickOffX()` and `getRightClickOffY()` and used by every consumer, is
    its integer part toward zero. The offsets a script reads are `int(off + pan)` toward zero. Return to the centre moves the state by a fraction `6.875 * dt` of the remaining distance per
    update (zoom independent) and sets it to 0 when closer than 0.001; the integer pan therefore reaches 0 once the state is below 1. Measured fraction per frame 0.1151 to 0.1153 at 60 Hz
    (0.2297 at 30 Hz, 0.0478 at 144 Hz): divided by the frame time 6.88 to 6.92 in all six legs, the model 6.875 (the small excess is the integer truncation of the pan). Source: oracle, `check_pan.py` (P3 return rate lines).
P2a. **The return to the centre stops once the shown pan is zero.** The return step is skipped while both shown (integer) pan values already equal the target 0; the fractional state then keeps whatever it had (up to 0.999 per axis), and the next
    pan starts from that leftover instead of from 0. The only effect is a start offset below one unit; nothing a player can see. Source only (not observable from Lua: the fractional state is not exposed).
P3. **Aim pan.** The pan reads the player's **aiming flag** (the one the player's movement uses: [player-aiming](../sim/player-aiming.md) AIM-A, AIM-C1), not the raw input: the flag is on while the aim input is held
    (the aim key, default left control, `Aim=key:29`, **or** the mouse right button, the second binding of the same action, `altCode:10001`; the shipped bindings file shows both), whatever is in the hands, **and** while an
    attack, shove, stomp or grab animation plays (the pan then follows the mouse although the input was released), and it is **off** while the player is in a bump fall, picking up or putting down a body or farming even with the input held.
    Over an inventory window the pan is skipped (this rule's own check, besides the player's). Measured: a held right mouse button gave a pan of 1249 after 292 frames against the control key's 1253 after 300, both on the model. While aiming (and the other conditions of P1), with the mouse at `(mx, my)` in window pixels and the viewport `vw` by `vh`:
    `dx = mx - vw/2`, `dy = my - vh/2`; if `vw > vh` then `r = vh/vw` and `dx = dx r` else `r = vw/vh` and `dy = dy r`; then `r = r * vw / 1366`;
    `minpan = min(vw, vh)/2 - min(vw, vh)/6`; `len = hypot(dx, dy)`; if `len < minpan` the target is `(0, 0)` (a dead zone, an ellipse in window pixels because only one axis was scaled),
    else `s = (min(len, min(vw, vh)/2) - minpan) / len` and the target is `(7 dx s / r, 7 dy s / r)`. The state moves toward the target by the fraction
    `0.6875 * Z * dt` of the remaining distance per update, every update (so the approach is exponential, time constant `1 / (0.6875 Z)` s: 1.45 s at Z = 1; slower zoomed in, faster zoomed out), no overshoot. **`dt` is the wall-clock time since this camera's previous update in whole milliseconds** (not the game clock, not affected by game speed): at 144 Hz the steps alternate between 6 and 7 ms, so the per-frame
    step varies by about 8 percent from frame to frame around the mean; a second update inside the same millisecond has `dt = 0` and moves nothing; the very first update after start moves by the factor for `dt = 1 / 110` s. A faithful port keeps the millisecond clock. Source: source (the clock), oracle for the means.
    Measured at 1280 by 720, pointer at `(1240, 360)` (the game reads it as `(1240, 359)`, P10, so the target is `(1294.9, -3.8)`; the rates below do not depend on it): approach fractions per frame 0.00572, 0.00858, 0.01718, 0.02293 at Z = 0.5, 0.75, 1.5, 2.0
    (60 Hz) and 0.02288 at 30 Hz and 0.00477 at 144 Hz at Z = 1, i.e. `k / (dt Z) = 0.6864 to 0.6878` in all six, model 0.6875 (the earlier exploration run, at Z = 0.25, 0.75, 1.5 and 2.5, gave 0.6867 to 0.6877); the pan at the end of a 300 frame hold equals the model's (`(1253, -3)`, `(0, -1299)`, `(609, 719)`, `(-1096, -1086)` against model values `1254`, `1300`, `(609.5, 719.4)`, `(-1097, -1087)` for the targets `1294.9`, `1341.3`, `(628.9, 742.2)`, `(-1132, -1121.8)`; the right mouse button gave `1249` against `1250`); mouse positions inside the dead zone (400 px from the centre on a 1280 wide window) gave a pan of 0.
    The largest target is about `7 * 1366 / 6 = 1594` for any resolution. Source: oracle, `check_pan.py` (P3 lines), `aim.lua`, `aim_rates.lua`. The aiming flag is the player's (the movement's), read by the camera **in the player's own update before the player reads its inputs for that update** (O5), so the pan follows the flag of the update before: a delay of one update, which our program keeps (deviation D057, measured); the animations of an attack count (above). Source.
P3a. **The right mouse button only counts as the aim input after it has been held for 0.15 seconds.** The aim action has two bindings (P3). The key binding counts at once; the mouse button binding counts only when the button has been down for at least 0.15 s of real time,
    counted from the first game update that sees it down (the real time of each update is added while the button stays down, so at 60 Hz it counts on about the ninth update after the one that saw the press, at 144 Hz on about the twenty-second), and not at all, until the button is
    released, when the press landed on an interface element that took it. A press shorter than 0.15 s (a click: the right-click context menu) therefore never aims, never makes the player face the mouse and never pans. The pan starts one update after the aim input
    counts (P3's one-update delay). The button reads down for every other reader the moment it is pressed; only the aim action is delayed. Measured (run `camsuite3`, same pointer move, aim button 1 update after it): with the control key the player's aiming flag was
    on 2 frames after the pointer reached its place and the first pan value came 1 frame later (`a_right600`, frames 13, 15, 16); with the right button the flag came **10 frames after** the pointer reached its place and the pan 1 frame later (`a_rmb_right600`, frames 14, 24, 25; 166 ms
    against 33 ms of wall clock, so about 130 ms of delay on top of the key's, which the 0.15 s of source and the two-frame latency of the key explain within a frame). The tap legs of `walkpan.lua` (6 to 24 updates) give the threshold directly (see Harness). Ours today: the button counts at once
    (the aim and the pan start one frame after the press, a click twitches the camera and turns the player). Source: source for the 0.15 s and the interface capture; measured for the delay's size.
P4. **Pan key.** `PanCamera` is unbound by default (`key:0`); once bound (`getCore():addKeyBinding(KeybindId.PAN_CAMERA, ...)`) it works for player 0 while held, with the pointer pair `(mx, my)` of P10:
    the same `dx, dy, r` as P3, the vector length limited to `min(vw, vh)/2`, the target `(2 dx / r, 2 dy / r)` (its length is at most 1366 at any resolution; at
    `(1100, 499)` on 1280 by 720 the target is `(981.8, 527.4)`) and the same rate `0.6875 Z dt`. It works while the game is paused, takes priority over the aim pan, and nothing else gates it except
    `blockMovement`. Measured: pan `(952, 511)` after 240 frames at Z = 1.25 (model `981.8 (1 - (1 - 0.0143)^240) = 951`), both unpaused and paused; with the aim key also held the pan reached `1244` of the pan key's target `1280.6` (model 1240), not the aim pan's `1294.9` (model 1255 at the same time). A collapsed inventory panel
    does not auto-expand while the key is held (Lua). Source: oracle (`pa_pankey_paused`, `pa_pankey_run`, `pa_both`).
P5. **Pause.** The aim pan needs a running game: at game speed 0 its branch is skipped and the pan glides back to the centre (from 1028 to 2 in 50 frames, `pa_aim_paused`); the pan key's does not (P4).
    In multiplayer the game speed read is always 1. Source: oracle.
P6. **Joypad pan** (source only; no controller can be attached to the headless client): for a player with a bound joypad, if the player is aiming or looking from a vehicle, RB is held and the aim has been centred since
    the last time it was ignored, the target is the right-stick axis (each axis -1 to 1) times 1500 and the rate is the same `0.6875 Z dt` fraction per update; otherwise return to the centre (P2).
    The pad's aim reticle is separate: it sits at the viewport centre minus `20 * scale / Z` pixels and moves with the stick (dead zone 0.2, `(|a| - 0.2) / 0.79` clamped, eased from `0.01 / Z` to 0.98
    of the viewport half-size; the mouse is replaced by it in the aim maths).
P7. **Vehicle pan** (source only; a driven run was tried and could not reach the speed, see "Not observed"): needs `panCameraWhileDriving` (default off; on in the Steam Deck defaults), a vehicle speed above 1 km/h.
    `s = speed_kmh * fake / 10 * Z`, `fake = 1` in single player. The heading is smoothed: while the speed is 1 km/h or less the smoothed heading is the current heading; while faster, when the
    angle between them is more than 1 degree the smoothed heading moves 10 percent of the way to the real one per update (the fraction is `max(angle/180/fps, 0.1)`, which is 0.1 at any usual frame rate)
    and is not renormalised. The target is the smoothed heading scaled by `s` and projected like a world offset (`64 s (hx - hz)`, `32 s (hx + hz) - 192 pz`, integers), with the player's level term, then
    each axis is limited so that the view centre plus the target stays inside `[150 Z, size - 150 Z]` of the picture size. If `|s| < 5` (speed below `50 / Z` km/h) the pan does **not** approach the target but
    returns to the centre with the fraction `6.875 dt (1 - |s|/5)`; at `|s| >= 5` the state moves toward the target at a **constant** speed of `1.875 * 55 * Z * dt` units per update (103 Z units per second, a quarter of
    that when the player's screen position is within 75 Z units of the picture edge), by integer parts. With the option on and a vehicle the player is looking out of (aim key held in a vehicle) the aim pan is
    replaced by this branch while the speed is above 1 km/h. Source only. Also in a vehicle: the automatic zoom aims for the largest level (Z4).
P8. The option `panCameraWhileAiming` (default **on**; Steam Deck first run on) is applied at once; with it off the aim pan is skipped and the pan returns to the centre. Source: oracle (`a_off_right600`: largest pan 0 at the mouse position that gave 1295 with the option on).
P9. **What the pan feeds.** The pan is added to the offsets (F1), shifts the player's see-through mask and the aim cursor's mask, the view cone's blur centre, the fog circle's centre (by `pan / Z`),
    the weather and puddle shader offsets, and drives the automatic zoom's extra term (Z4). `IsoCamera.getRightClickOffX/Y` is the only Lua view of it. Source.
P10. **The pointer the game reads.** Every reader in the game (the pan of P3 and P4, the aim direction, the picking, the Lua functions `getMouseX()` and `getMouseY()`) reads one integer pair `(x, y)` made from the window pointer once per update: `x` is the window pointer's x cut toward zero;
    **`y` is the window pointer's y cut toward zero minus one (0 stays 0)**; and while the cursor is not locked inside the window the pair is first cut to the window, `0 <= x <= W - 1` and `0 <= y <= H - 1` (a pointer outside the window, which happens while a button is held and
    dragged out, reads as the nearest edge, so the pan target keeps the direction of the edge point and does not turn with the pointer beyond it). The one-pixel shift is in every recorded row of the suite: the script's pointer `(1240, 360)` was read as `(1240, 359)`, `(640, 160)` as `(640, 159)`, `(1000, 600)` as `(1000, 599)`, `(100, 60)` as
    `(100, 59)`; the aim pan of the pointer `(1240, 360)` had the target `(1294.9, -3.8)`, not `(1294.9, 0)`, and the measured pan of 240 frames at that place ended at `(1253, -3)` (P3). The effect of the shift is at most 13 units of pan target and one pixel in the aim point.
    Whether the pair read in an update is the pointer of that update or of the one before is source only (the pointer state of an update looks to be the one gathered before the previous update; at 60 Hz 16 ms; not observed).
    `Mouse.getX/Y` as the world picking functions use them is that pair times the **player 0** zoom, truncated; the interface uses the pair itself. The world picking functions are in K10. Source: oracle for the one-pixel shift (`mx` and `my` of the suite's rows against the script's pointer
    positions); source for the cut to the window, the integer cut and the lag.

## Zoom (Z)

Zoom values are factors on the world area shown: **bigger = zoomed out**. "Out" means scrolling toward larger values, "in" toward smaller ones.

Z1. **The list.** The built-in levels are 2.5, 2.25, 2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5, 0.25 (percent: 250, 225, 200, 175, 150, 125, 100, 75, 50, 25). The option `zoomLevels2x` is a `;`-separated list of integer
    percentages: an element not in the built-in list is dropped (110 is dropped), 100 is always added, duplicates are dropped, the result is sorted largest first; an empty text means all ten levels;
    **one element that is not an integer rejects the whole text** and the old value stays. A fresh install writes `zoomLevels2x=50;75;125;150;175;200`, so the default list has **seven** levels (2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5)
    and `getMinZoom()` is 0.5, `getMaxZoom()` is 2.0; a profile without the key (our scratch profiles) has all ten (0.25 to 2.5). `getDefaultZoomLevels()` returns the ten percentages. Changing the list from the options
    screen calls `getCore():zoomLevelsChanged()`, which re-creates the buffer and **sets every player's zoom and target to 1.0**. Measured: `75;125;110;200;75` gave the list 2.0, 1.25, 1.0, 0.75 (110 dropped, the duplicate dropped, 100 added; min 0.75, max 2.0; walking out from 1.0 gave 1.25, 2.0, 2.0 ...), `75;abc;125` left the old text,
    the empty text gave all ten (0.25 to 2.5) and `50;75;125;150;175;200` gave min 0.5 and max 2.0, each followed by a zoom of 1.0. Lua's `setZoomLevels(a, b, ...)` replaces the list with exactly the given numbers (no sort, no
    filtering, no 100) and does not reset the zoom; the tutorial uses it; a later list-changing call overwrites it. Source: oracle (`zoom_list`, `levels_*` events), source for the option parser.
Z2. **Scroll.** `getCore():doZoomScroll(p, del)`: `del > 0` makes the target the next larger level (out), `del < 0` the next smaller (in); it steps from the **target**, not from the shown zoom, so three quick
    scrolls end three levels away (`z_double`: targets 1.25, 1.5, 1.75 while the zoom was still on its way); at an end of the list nothing happens; if the current target is not a list element (a list set from Lua
    that excludes it) a scroll does nothing; with the zoom switch off the target is 1.0 and scrolling does nothing. `getNextZoom(p, del)` returns the level `doZoomScroll` would pick, and `getNextZoom(p, 0)` the
    target. Source: oracle (`zoom.lua`, `mech.lua`), source.
Z3. **The smooth step.** Each frame the shown zoom moves toward the target by `0.03 * m` (manual zoom) where `m` is the frame multiplier divided by the true multiplier (equal at normal speed), without overshoot;
    when closer than 0.001 or when the step would pass the target, it lands on the target. At 60 Hz that is 0.024 per frame (a level of 0.25 in 10 frames, 0.167 s; from 1.0 to 1.25 in 11 frames), 0.048 at 30 Hz,
    0.01 at 144 Hz: **1.44 zoom units per second at every frame rate** (30, 60 and 144 Hz measured, `0.048 * 30 = 0.024 * 60 = 0.01 * 144 = 1.44`) and at every game speed. It continues in a paused game. The zoom changes between the
    update and the draw of the frame, and the offsets of that same frame use the new zoom (`pred_prevzoom` against `pred` in the zoom trace: the new zoom, every frame). The step also marks the visibility stack for recalculation. Source: oracle,
    `check_zoom.py` (Z3 lines: 10, 20 and 50 steps of the model size at 30, 60 and 144 Hz; the last step of a move lands on the target: 0.01 at 60 Hz).
Z4. **Automatic zoom** (`autozoom`, per player, four flags in the options file, default off; the Steam Deck first run turns it on for player 0 with the list 75;125;150;175;200 plus 100). With it on, each frame the
    target is set to: `base + extra`, `base` the smallest level (zoomed in) when the player is **indoors** (the square has a roof/room), or when a zombie that hunts the player and can be seen is within 6 tiles, or when a
    zombie targeted the player within the last 5 seconds at normal speed (the counter runs in game-multiplier units, 240 units); otherwise the largest level (zoomed out), except that running or sprinting outdoors always gives
    the largest level; `extra = min(1, |pan| / 300)` with `|pan|` the length of the pan vector; the sum is capped at the largest level; in a vehicle the target is the largest level. The shown zoom walks to it at **one fifth of the
    manual speed**: `0.006 * m` per frame, 0.0048 at 60 Hz (0.288 per second); scroll input is still accepted but is overwritten the same frame. The Lua UI hides the zoom radial entries while it is on. Measured: outdoors idle target 2.5
    (the largest level of the profile's list), outdoors running 2.5, indoors idle 0.25, step 0.0048 in 281 of 282 and 261 of 262 frames; the aim-pan term was measured indoors (aim at the screen edge: target 0.25 rising to 1.25 as the pan reached 300 units; `az_in_aim`); the zombie-hunting term did **not** trigger (a zombie made 4 tiles away with the usual script did not target the player in 1,500 updates, `az_zombie`:
    target stayed 2.5) and stays source only, as does the vehicle target.
Z5. **Per-player zoom:** each player has its own shown zoom, target and automatic flag; the wheel and the two keys act on player 0 (wheel) and on every player that uses the keyboard scheme (keys,
    index 0 only; other players use the pad scheme). A pad player zooms with the back-button radial (Lua) unless the automatic flag is on. Source only for players other than 0.
Z6. **The zoom switch** (`zoom` option, default on): with it off the target and the shown zoom are forced to 1.0 every frame, `isZoomEnabled()` is false, `getMinZoom()`, `getMaxZoom()` and `getNextZoom()` all return 1.0, scrolling does nothing; with it
    on again the zoom stays 1.0 and the list is back. The option screen calls `zoomOptionChanged(inGame)`. Safe mode (no off-screen buffer: the FBO cannot be created or is forced off) behaves as "off". Source: oracle
    (`switch_*` events).
Z7. **Input.**
    (a) Mouse wheel: handled every interface update for **player 0** by the interface layer unless an interface element under the mouse consumes it (a Lua `onMouseWheel` that returns true); a wheel up (positive state)
        is `del = -1` = zoom **in**, a wheel down `del = +1` = zoom out; the amount is only a sign (a burst of notches in one poll is one step); no modifier, pause, text-entry or automatic-zoom check; the Lua event `OnMouseWheel(wheel)`
        fires first for every non-zero wheel, consumed or not. Measured with real wheel notches on the hidden display (`wheel.lua`): one notch up = target 1.0 to 0.75, one notch down = 0.75 to 1.0 and 1.0 to 1.25; three notches sent in successive frames = three steps
    (1.25, 1.0, 0.75, 0.5); eight notches down from 1.25 stop at 2.5 and twelve up stop at 0.25 (the ends clamp); the Lua event received +1 for a notch up and -1 for a notch down (29 events, none missing). A burst inside one poll (one step) and the consumption by interface elements are source only.
    (b) Keys: `Zoom in` (default "=", key 13) = one level in, `Zoom out` (default "-", key 12) = one level out, on the key press edge only (no repeat: holding the key for 90 updates gave one step, `k_hold_minus`),
        for every keyboard-scheme player, not while a text box is being edited and **not while the game is paused** (a press in the paused run did nothing). Source: oracle (`k_tap_equal`: 1.0 to 0.75; `k_tap_minus`: 0.75 to 1.0; `k_hold_minus`: 1.0 to 1.25 once; `pa_zoom_paused`).
    (c) The pad's zoom buttons exist as bindings but are unbound; the shipped pad route is the back-button radial. (d) `screenZoomIn()` and `screenZoomOut()` are Lua globals with empty bodies (measured: calling both left the target at 1.0 after 60 updates).
    (e) No touch, numpad, trackpad or cursor-centred zoom exists: zoom is always about the player's screen point (projection.md Z2), never about the mouse.
Z8. **Resize.** A change of the window size (resolution change, fullscreen toggle, dragging; polled every frame) re-creates the picture buffer: **every player's zoom and target return to 1.0**, the list is re-read, the Lua event
    `OnResolutionChange(oldW, oldH, newW, newH)` fires and the visibility stack is marked. Source: oracle (`size_*`, tz 1 and zoom 1 or 0.8 after each change from zoom 2.0).
Z9. **The reported zoom depends on the load size.** The size at world load (`W0`, 1280 by 720 by default) is remembered once per load. When the window is wider than `W0`, the zoom the game reports and uses everywhere is the
    selected level times `W0 / W` (float): at `W0 = 1280` a window of 1600 reports 0.8 at level 1.0 and 1.0 at 1.25 and 0.6 at 0.75; a 1920 window reports 0.6667, 0.8333, 0.5; a window not wider than `W0` (1024) reports the level.
    So a larger window shows the same world area as at load, not more. `getMinZoom()`, `getMaxZoom()` and `getNextZoom()` are the levels (not scaled), `getZoom()` is the scaled value; the offscreen size `ow` is `int(vw * Z)` with the
    scaled value (1600 wide at level 1.0: 1280 by 720). Source: oracle (`check_zoom.py` Z8 lines, nine sizes and levels; the offscreen size is computed in 32-bit floats: 1920 wide at level 1.25 gave 1600 where double arithmetic gives 1599; the offsets of F1 hold with the scaled `Z` and the new `W`, `H`, X within one unit, `rs_*` tags).
Z10. **Zoom limits:** nothing but the list; there is no minimum zoom tied to the resolution (the Lua tutorial's check against 2560 is a script rule only). Source: oracle, source.
Z11. **Where zoom is used:** the projection (`ortho2D(0, vw Z, vh Z, 0)`, world units per pixel = Z), the picture buffer size, culling margins (K), the audio parameter `CameraZoom = (Z - min) / (max - min)` (K12), the world to screen
    Lua functions (L), the size of cursors and the reticle (`1/Z`; the reticle only with `reticleCameraZoom`), world icons and progress bars (`/ Z`), precipitation scaling (K8), outline radius (K9), the world item atlas choice (K9).
    Source.
Z12. The save-game thumbnail forces the zoom to 1.0 and recentres, draws one frame, restores the zoom and recentres again (K13). Source only.

## Viewport, size and split screen (V)

V1. **Window.** `W`, `H` are the window size (default 1280 by 720, options `width`, `height`); the size is polled every frame; there is no DPI or content scale handling. The picture buffer texture is a power of two at least as large
    as the window (2048 by 1024 at 1280 by 720: oracle `getOffscreenTrueWidth/Height`), one texture for all players. Source: oracle, source.
V2. **Player viewports.** `vw = W/2` if more than one player else `W`; `vh = H/2` if more than two players else `H` (integer division). Left: `W/2` for players 1 and 3 else 0; top: `H/2` for players 2 and 3 else 0.
    1 player: the window; 2 players: two columns (player 0 left, player 1 right), each `W/2` by `H`; 3 or 4: quadrants, player 0 top-left, 1 top-right, 2 bottom-left, 3 bottom-right (the fourth stays black with 3 players).
    `getPlayerScreenLeft/Top/Width/Height(p)` return these; at one player they were 0, 0, 1280, 720. Source: oracle (one player), source (the rest). `numPlayers` is the highest used slot + 1 on creation, so slots 0 and 2 alone give two columns (an edge case).
V3. **Offscreen size per player** `ow = int(vw Z)`, `oh = int(vh Z)` (`getOffscreenWidth(p)`, `getOffscreenHeight(p)`): 1600 by 900 at Z = 1.25 (oracle `sizes`). The projection draws `ow` by `oh` world units into the `vw` by `vh` pixels
    of that viewport (rendered 1:1 by the final pass); the 2D viewport and scissor for player n are its viewport. Source: oracle, source.
V4. **Order per frame with several players** (draw): for each existing player in turn the game sets the instance, the camera character and the frame state, then draws that player's world with that player's camera; one present of the buffer; a text pass per
    player; then the interface. The no-argument camera functions (`getCameraOffX()`) read the **current instance's** camera, which is the last player processed (player 0 in single player). Source only.
V5. **Frame state copied for the draw**: at the start of each player's draw the game copies the camera character's x, y and level, its square and room, the offsets, the offscreen size and the zoom; every later "level of the player" test of the draw uses `floor(camZ)`
    of that copy. Source only.
V6. **Per-player mouse:** only player 0 has mouse picking and aim pan (K10, P1); pad players use their reticle. Source only.
V7. **The model camera.** Characters, vehicles and items drawn as 3D models use a separate orthographic camera: a box of `ow / 1920` by `oh / 1920` units, turned 30 degrees about X and 135 degrees about Y, scaled by 0.0471405, the vertical unit
    `sqrt(6) = 2.44949` per level, centred on the camera character's **exact** position minus the pan converted to world units. Because the tile layer uses whole-unit offsets (F1, P2) and the models the exact position, the two differ by under one unit; the
    game measures the difference once per frame at a chunk corner (the corner of the 8 by 8 chunk the player stands in, on the camera's level) and adds it as a correction to the 2D positions that must line up with models (name tags, speech bubbles, the Lua
    `isoToScreenX/Y` and `renderIsoCircle/Rect/Line` results, model depth ordering, the chunk picture quads); this correction is always on in a stock client (a debug-only switch defaults on). The reverse conversions (`screenToIsoX/Y`, the mouse picking) do not apply
    it. Source only; the model camera's constants are also in `spec/render/characters.md`.

## What the camera decides to draw, load, pick and cull (K)

These are consequences of the five camera numbers; each is *camera-dependent behaviour the camera plugin must expose*, not new camera state. Numbers are from the source (class E) and are **source only** unless a row says otherwise; the existing render
specs measure the pictures they produce.

K1. **Screen tile box** (for the light update and the occlusion grid): the four screen corners of the zoomed picture projected to tiles at levels 0 (top corners) and 6 (bottom corners); expanded by 2 and rounded to multiples of 8.
K2. **Chunk on screen:** an 8 by 8 chunk is drawn if the screen bounding box of its diamond (from the camera's lowest to highest drawn level plus one, plus an upward margin of 288 units when the chunk spans only level 0, 96 for levels 0 to 1, else 0, and for
    level 0 up to 1024 above the corner) overlaps the zoomed picture with no margin: off screen when `maxX <= 0 or maxY <= 0 or minX >= ow or minY >= oh`. Chunks that are off screen free their pictures. Levels are drawn in pairs (-2..-1, 0..1, 2..3 ...); a
    pair's bound is 1024 wide and `512 + 192*2 + extra` high, divided by Z, and must overlap the viewport. Chunk pictures are 1024 by 1024 at every zoom (a high-resolution variant exists only behind a debug option, default off); a zoom change invalidates the chunk
    pictures kept for the old zoom.
K3. **Levels and buildings above the camera:** a square is drawn when it passes the cutaway test for the player's level `floor(camZ)`: buildings in the collapsed set hide squares above the player's level (unless a multi-level object reaches down), underground hides everything above,
    the floor over the top of stairs is kept, orphan-structure squares are cut; details and the cut-away ranges (6 tiles for the first point of interest, 3 for others, 6 for the first two when aiming) are in [cutaway](cutaway.md). Points of interest are the player's square, the climb target,
    the square under the mouse while aiming with the mouse, and the squares left and right of the player's. A collapsed building is blacked out beyond 10 tiles squared distance 100.
K4. **Moving objects and zombies:** a zombie or animal keeps its model if its screen position is inside the zoomed picture with a **100 unit margin** on all four sides for any local player and it is visible or could be seen; models are limited to the 510 most relevant zombies
    (relevance: +100 seen / +10 could see, -20 for each room mismatch, minus the distance, +300 within 20, +300 within 15, +1000 within 10); a vehicle is drawn if the bounding box of its four shadow corners (over Z) overlaps the viewport, retried lowered by its body height; the
    player's own character is always drawn if its square passes K3.
K5. **Chunk loading follows the player:** each tick the loaded window is centred on the player's chunk (when the player is in a vehicle the centre is shifted by `round(facing * s)` tiles along the player's facing, `s = speed_kmh / 5` for the driver and `min(2 * speed_kmh / 5, 20)` for a passenger) and is `13` chunks across at 1280 by 720, up to `19` at
    1920 by 1080 and above (`int(13 * min(1, max(W/1920, H/1080)) * 1.5)`, made odd, capped at 19), fixed at world load from the load size; it does not depend on the zoom. The light update area is that loaded grid.
K6. **Fade and see-through** (details in [cutaway](cutaway.md) and [draw-order](draw-order.md)): things that obscure the player (the player's square and the diagonal squares in front of it, three deep) become 0.66 translucent when their screen bounds overlap the 128 by 256 box at the player's feet
    (`XToScreen/YToScreen(player) - (64, 224)`); trees with a name containing XL turn translucent inside the see-through mask: a 128-unit-radius rectangle region of the mask texture centred at the picture centre shifted by the pan (and the second one at the aim cursor), and
    `tree.x >= floor(px) and tree.y >= floor(py)` (or aiming, or in a vehicle). The player is always opaque to itself.
K7. **Vision and lighting origin:** the vision polygon, the cone and the lighting seen-state use the camera character's exact position and `floor(camZ)` as origin; recomputed when the zoom, position, level, cone or look direction change.
K8. **Weather:** precipitation particles are tiled over the zoomed picture (`ceil(ow / tile) + 2` cells, grid origin `-(offX mod tile)`) and scale with the zoom: `zoomMod = clamp((Z - 1) * 2/3, 0, 1)` (zero at Z <= 1) grows snow particles by `1 + zoomMod` and rain streaks by `1 + 2 zoomMod` in length,
    and the strength `1 - (Z - 0.5) * 0.375`; the fog overlay circle is `(2048 - int(512 f)) / Z` by `(1024 - int(256 f)) / Z` units for fog intensity `f`, centred on the viewport centre shifted by `-pan / Z`, drawn when `0.8 f * indoorsFactor > 0` (the factor moves 0.05 per update toward 0 indoors and 1 outdoors); the weather shader's
    zoom flag is 1 for Z > 2.0 and for 1.75 <= Z < 2.0, 0 at exactly 2.0 (an oddity to test at the picture); texture filtering: linear minification above Z = 0.5, magnification linear except at Z = 0.5.
K9. **Zoom-dependent drawing:** model outlines use a radius `0.5 - 0.12 Z`; world item models use the high-resolution atlas when high-resolution placed items are off or `Z >= 0.75`; chunk picture quads are filtered linearly only at Z = 0.75 (reported, not read); the aim cursor and the reticle are `1/Z` the texture size
    (the reticle only with `reticleCameraZoom`, default off); icons and progress bars placed in the world are `(screen - off) / Z`; the radar panel and clock are placed by the viewport, not the camera.
K10. **Mouse and world:** `Mouse.getX/Y` = window mouse position times player 0's `Z`. `XToIso(sx, sy, level) = ((sx + offX) + 2 (sy + offY)) / 128 + 3 level` and `YToIso = ((sx + offX) - 2 (sy + offY)) / -128 + 3 level` with the shown (pan included) offsets; the picked tile is `floor` of these at the
    player 0's level; the Lua `screenToIsoX/Y(p, sx, sy, z)` subtract the viewport's left/top, multiply by `getZoom(p)` and use the player's camera; `isoToScreenX/Y(p, x, y, z)` give `left + (XToScreen(x + fix, y + fix, z) - off) / Z`. Context-menu picking of floor items uses a radius of `48 / Z`. The gamepad aim point
    is converted with the current instance's camera at level 0 regardless of the player's level. A vehicle pick converts without the zoom (correct only at 1.0; a quirk). Object picking (player 0 only) tests the chunk pictures' rectangles at the current zoom; an object whose chunk picture does not exist at this zoom cannot be picked. Source.
K11. `screenFilter` (`nearest` default or `linear`) is the texture filter of the picture buffer when it is presented. Source.
K12. **Audio:** the sound parameter `CameraZoom` is `(Z - minZoom) / (maxZoom - minZoom)` of the first living local player, with the list's min and max (0 to 1; `(Z - 0.25) / 2.25` with the ten-level list, `(Z - 0.5) / 1.5` with the default option list; NaN if zoom is off). The listener is the player,
    not the camera; ambient emitters use the distance to the players. Source only.
K13. **Save-game thumbnail** is 256 by 256 pixels cut from the centre of the player's viewport at zoom 1.0 (without the pan reset), drawn through the weather shader. Source only.
K14. **World map and other interface zooms** (the world map window, the character preview) have their own zoom and are not part of the camera.
K15. **Multiplayer visibility of remote players** depends on the window width, not the zoom: a remote player is drawn within `maxDist = clamp(80 + 240 t, 80, 320)` tiles with `t = (vw(0) - 1920) / 5760` (80 at 1920 wide, 320 at 7680), and always within 2 tiles. Source only.
K16. **World markers** (arrows and homing points) update and draw only for the player whose view is being drawn; a marker is on screen when inside the viewport shrunk by 100 pixels on each side; off screen the arrow sits on that border along a ray from the centre; a homing point shows when the tile distance is
    below 200 and sits `130 / Z` pixels from the centre, clamped to the border. Name tags, speech bubbles and the action progress bar anchor at `(XToScreen - off - render offset) / Z` plus the model correction of V7 and fixed vertical offsets (+128 for tags, -128 for the bar). Source only.
K17. Other readers of the offsets that only project: flares, the corpse-fly debug squares, the debug path and physics drawers, the building-room editor overlay, the mannequin and trap picture lookups by zoom. They add no rule beyond the projection. Source only.

## Lua-visible surface (L)

Names and signatures only (class D); all confirmed against the runtime: `IsoCamera` static methods `getOffX([p])`, `getOffY([p])`, `getTOffX()`, `getTOffY()`, `getLastOffX()`, `getLastOffY()`, `getRightClickOffX()`, `getRightClickOffY()`, `getCameraCharacter()`, `getCameraCharacterZ()`,
`setCameraCharacter(char)`, `SetCharacterToFollow(char)`, `clearCameraCharacter()`, `getScreenLeft/Top/Width/Height(p)`, `getOffscreenLeft/Top/Width/Height(p)`, `getTargetTileY()` (dead: always 0), `setTargetTileY`, `setOffX/Y`, `setLastOffX/Y`, `update()`, `updateAll()`, `init()`, and the static
`IsoCamera.playerOffsetX/Y`. The camera objects and the frame-state object are visible as userdata only. `getTOffX/Y` equal `getOffX/Y` (the target equals the current in stock play). Global: `getCameraOffX()`, `getCameraOffY()`, `getPlayerScreenLeft/Top/Width/Height(p)`,
`isoToScreenX/Y(p, x, y, z)`, `screenToIsoX/Y(p, sx, sy, z)`, `getMouseX/Y()`, `getMouseXScaled/YScaled()`, `setZoomLevels(...)`, `screenZoomIn()`, `screenZoomOut()`, `setActivePlayer`, `renderIsoCircle/Rect/Line`. `getCore()` methods: `getZoom(p)`, `getNextZoom(p, del)`, `getMinZoom()`, `getMaxZoom()`, `doZoomScroll(p, del)`, `isZoomEnabled()`,
`setZoomEnalbed(bool)` (sic), `getOptionZoom()`, `setOptionZoom(bool)`, `zoomOptionChanged(bool)`, `zoomLevelsChanged()`, `getOptionZoomLevels2x()`, `setOptionZoomLevels2x(str)`, `getDefaultZoomLevels()`, `getAutoZoom(p)`, `setAutoZoom(p, bool)`, `get/setOptionPanCameraWhileAiming`, `get/setOptionPanCameraWhileDriving`,
`get/setOptionReticleCameraZoom`, `getScreenWidth()`, `getScreenHeight()`, `getOffscreenWidth(p)`, `getOffscreenHeight(p)`, `getOffscreenTrueWidth()`, `getOffscreenTrueHeight()`, `setScreenSize`, `setResolution("WxH")`, `setResolutionAndFullScreen`, `get/setOptionScreenFilter`, `getCurrentPlayerZoom()`, `setFramerate(index)`, `TakeScreenshot`,
`addKeyBinding`. Character: `isHeadCameraZ()`, `setHeadCameraZ(bool)`, `getOffsetY()`, `setOffsetY(f)`, `isAiming()`, `isLookingWhileInVehicle()`. Events: `OnMouseWheel`, `OnResolutionChange`, `OnMouseMove(mx, my, mxw, myw)`, `OnPlayerUpdate`, `OnTick`, `OnTickEvenPaused`, `OnPostRender`, `OnRenderTick`. There is **no** event for a zoom change
or a camera move. `PlayerCamera`'s own methods and the picture-buffer object are not exposed to Lua.

## Absent from the stock camera (N)

No screen shake, recoil kick, damage flinch, explosion shake or gunshot kick (the source has none; the only shaking in the code is tree and wind wobble on world objects). No edge scrolling and no mouse-edge scroll (the pan needs the aim input or a bound key). No look-ahead or lead in the travel direction on foot. No easing of position or level (F2).
No clamp at the map edge or the loaded area. No cutscene camera, scripted camera path or spectator/ghost/admin camera in the stock client (admin ghost and invisible modes do not move the camera; the tutorial only turns the automatic zoom off and shortens the zoom list). No zoom about the mouse. No per-state offsets for sleeping,
sitting, lying, crawling, sneaking, being carried or falling. No minimum zoom tied to the resolution. No scope, binocular or night-vision zoom or camera change (searched the character, player and weapon code for any use of the zoom or the camera outside the cases listed above).

## Not observed in the stock client (and why)

| Behaviour | Rows | Why not observed |
|---|---|---|
| Vehicle pan, heading filter, camera level while driving over bumps, automatic zoom in a vehicle | P7, F4, Z4 | A spawned car could be started and entered from Lua (and its camera level at rest and the step on getting in and out were measured), but it never passed 2.2 km/h with the throttle key held in three tries on grass and on the street (the pan needs zoom times km/h over 10 of at least 5, so 20 km/h at zoom 2.5); question render.camera.vehicle.001. |
| Joypad pan, the pad reticle, the pad zoom radial | P6, Z7c | No controller in the headless client; render.camera.pad.001. |
| Split screen, second player join, per-player zoom of players 1 to 3, the fourth black quadrant | V2, V4 to V6, F11, Z5 | One local player only; render.camera.split.001. |
| The picture while the player moves (pixel level) | F2, V7 | The screenshot oracle keeps the player still; render.camera.moving.picture.001. The numbers a script can read were measured at every frame. |
| Falling, getting up, being carried, crawling, lying camera terms | F8 | No state sets a camera term in the source; the sneak, sit and asleep flags were set from Lua and gave nothing; not driven through the real animations. |
| Which interface elements consume the wheel; several notches in one poll | Z7a | render.camera.wheel.consume.001; the notches of the suite arrive in separate frames. |
| Automatic zoom with a zombie hunting the player (the 5 second term) | Z4 | The zombie of the probe never targeted the player (`az_zombie`); a zombie that actually hunts is needed (a script that keeps one walking at the player and in view). |
| Zombie model culling at the screen edge (the 100 unit margin) | K4 | The probe (`cull.lua`) put one zombie at a time at 32 places around the picture edge; all were culled with alpha 0, inside the picture as well (the zombies were not seen), so the margin was not reached. |
| Culling margins, chunk bounds, fade targets, weather scaling, model correction | K1 to K17, V7 | Pictures or counts, owned by the draw specs; the camera numbers they depend on are measured. The 510 cap needs a crowd scene. |
| Debug and server GUI cameras | F12 | Not part of a stock client. |
| Thumbnail, audio parameter | Z12, K12, K13 | Not visible from Lua in a headless run (the audio parameter could be read with the sound API; not tried). |

## Completeness: how the inventory was found

The decompiled tree was searched, not sampled; the commands are listed so that the search can be repeated on a new build (`version-port`), and their results are grouped by the rows that own them.

1. `grep -rl 'IsoCamera\|PlayerCamera'` over the tree: **128 files**. Each was opened (by the spec writer or the three research sub-agents of the session) and classified: 43 only apply the offsets to project (rows F1, F6, V7, K17; no rule of their own),
   41 decide what is loaded, culled, visible or drawn from the camera (K1 to K9, K15, K16, V3, V5), 13 write camera state (F9 to F12, O5: the frame loop, the player, the loading and disconnect states, the thumbnail, the debug and server states, the
   dummy camera character which the setter refuses), 31 other (per-player alpha and lighting copies, the audio manager and parameters, debug drawers, profiler: K12 and N). The class names are not in this spec; the list is in the gitignored `.local/class-e-reads/camera-2026-11-07.txt`.
2. `grep -rlE` for the zoom accessors (`getZoom(`, `getNextZoom`, `doZoomScroll`, `getMinZoom`, `getMaxZoom`, the buffer's own displayed-zoom getter and target-zoom setter, and the automatic-zoom flag): 56 files, 15 outside the 128 (the audio zoom parameter, the mouse class, the object picker, the context-menu logic, the world map, the animal path files): read; found the audio rule K12, the `48 / Z` pick radius K10 and the world map's own zoom K14.
3. `grep -rlE` for the offset readers (`getCameraOffX`, `getCameraOffY`, the camera array, the offset getter, the exact projection pair and the screen-to-iso pair): 68 files, 10 outside the 128 (flares, the occlusion helper, the path map debug, the ballistics aim point, the fly sound squares, the climb state's debug): read; found the pad aim point at level 0 (K10).
4. Writers: `grep` for the camera character setter and the follow function (30 call sites, F9 to F11), for the debug drag offset (writers only in the two debug states and the server GUI, F12), for the camera's own offset setters (none in Java or Lua), for the head-level flag
   (two climbing states, F4), for the pan fields (none outside the camera class), for `lastOff` (the interface update, F7). Shake: searched `shake`, `kick`, `jolt`, `rumble`, `recoil`, `flinch`, `bloodscreen`: only wind wobble, thunder sounds and muzzle-flash lights (N).
5. Options: every `newOption` of the options file writer was read and judged (list in the inventory): zoom, zoomLevels2x, autozoom, panCameraWhileAiming, panCameraWhileDriving, reticleCameraZoom, screenFilter, width, height, fullScreen, borderless, frameRate, vsync, lockCursorToWindow (cursor only) are camera or picture geometry; there is no
   shake, smooth-camera, view-distance, pixel-perfect, interface-scale or split-screen option in this build.
6. Lua surface: `.local/lua-api/surface.txt` (the runtime-generated list) grepped for zoom, camera, screen, offscreen, mouse, resolution, framerate, pan, isoToScreen, screenToIso: 21 global functions, the `IsoCamera` table (36 members), 56 `getCore()` method names (62 signatures) that match; the ones that matter are in L and the rest are cursor and reticle drawing options and the screenshot calls. The shipped Lua was grepped (client, server, shared) for the same names plus the key
   bindings: usages are in Z1, Z4, Z7, P4, L and K10 (coordinate conversions, icons, progress bars). Mods use the same functions, so L is the compatibility surface. No Lua event fires on zoom or camera change.
7. Runtime checks: every claim marked oracle was reproduced by a scripted stock client (the suite, 60 Hz with the cap changed to 30 and 144; the profile's window 1280 by 720 and the resize list), with a checker per rule family.

Not covered, with the reason: the contents of the interface that is placed from the viewport (moodles, clock, radar, inventory: interface specs); the picture rules the camera only feeds (cutaway, fade, lighting, fog: their own specs, cited in K); the world map and character preview zooms (K14); the multiplayer protocol; the audio listener beyond
the zoom parameter; the exact picker score maths and the stencil texture sizes (game data); the 3D model camera's per-model constants beyond V7 (`spec/render/characters.md`).

## Harness

Checkers `tests/oracle/camera/` (stdlib Python): `check_follow.py` (F1 to F3, O2), `check_zoom.py` (Z1 to Z8), `check_pan.py` (P1 to P5, P8). Scripts (Lua, run in the stock client by the motion runner): `follow.lua`, `zoom.lua`, `rates.lua`, `wheel.lua`, `aim.lua`, `aim_rates.lua`, `pause.lua`, `misc1.lua`, `autozoom2.lua`,
`mech.lua`, `resize.lua`, `death.lua`; `suite.lua` runs all of them (cull, aim_rates, drive and the death run last; run `camsuite3`, VALID, 0 Lua errors, 13 minutes) in one session: `python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label camera-suite --script tests/oracle/camera/suite.lua --seconds 2400`. The trace library
`camlib.lua` writes one line per frame event (`kind: cam`: update number, wall-clock ms, player position, offsets, previous and target offsets, pan, zoom, zoom target, multipliers, game speed, mouse, aim flag, vehicle speed). Goldens: `.local/golden/camera/` (not committed). Our implementation's harness `render_camera` (to write) compares the same per-frame numbers.

**Walking with the aim button held (added 2026-11-08).** `tests/oracle/camera/walkpan.lua` (not part of `suite.lua`; run it alone: `python3 tools/oracle/resource_guard.py run --role motion --label camwalk -- python3 tools/oracle/client_motion.py --accept-tos --label camera-walkpan --script tests/oracle/camera/walkpan.lua --seconds 900`) holds the right button with the pointer 520 pixels from the window centre in 16 directions 22.5 degrees apart while a walk key
(a and d alternate) is held for 180 updates, traces the 180 updates after the release, then presses the button for 6, 9, 12, 15, 18 and 24 updates standing with the pointer at `(1160, 360)` (P3a's threshold) and ends with the control key walking east for the key's own latency. It logs the moment of each press and release. `tests/oracle/camera/check_walkpan.py <mod_output.jsonl>` checks per leg: the pan frame by frame against the model of P3 fed with the pointer pair the game read (P10), the shown offsets against F1 plus the pan (walking moves the base only, the pan law does not change), and the delay of the aiming flag after the press. Our side:
`python3 tools/parity/camera/walkpan_ours.py --taps 0.05,0.1,0.2,0.3` starts `pz-client -nosound pzr play --frame-trace FILE` on a private hidden display, drives the real pointer, the right button and the walk key with `xdotool`, and prints the same per-leg numbers from the frame trace (the pan of each pass, the pointer, the button). Result on ours (2026-11-08, release build of the day, 1280 by 720, vertical sync on the hidden display, 89 passes a second): the pan of every pass equals the model of P3 within 0 to 1 unit in all 16 legs, with the pointer pair it was given (end pans of the 3 s holds: east 609, south-east 893 and 658, south 1384, west -610, north -1394 against the model's identical values; the target and the exponential approach are the stock's); but the pan starts in the first pass after the button goes down (10 to 13 ms) at every tap length, a 50 ms tap moves the camera 25 units and a 300 ms tap 130 (P3a says the stock moves nothing for a press under 0.15 s).

