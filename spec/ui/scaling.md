# Scaling and resolution of the interface: screen size, resize, font-size option, zoom, split screen, frame rate

Ledger ids: ui.scale.*
Tier: exact for the getters and the rules in S1 to S12; the interface-picture timing S13 is statistical
Oracle status: run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_B.py`) reproduced S1 (one size), S3, S4 (format), S6, S8 (one player) and S12 (option values); the rest is source only
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/scaling.md`
Related: [client-options](../data/client-options.md) (the file format and ranges of the options named here), [fonts-and-text](fonts-and-text.md)
F16 (the font-size option), [render-stage](render-stage.md) G5, G6, G12.

## Behaviour

The interface has **no scale factor**. One interface unit is one pixel of the window. When the window or the resolution is bigger, the
interface elements are not enlarged; they take the room they need from the font sizes (the font-size option picks a bigger set of
glyph images, fonts-and-text F16) and from Lua layouts that read the screen size. The world zoom does not affect the interface. The
screen size follows the window every frame; Lua is told by an event.

## Inputs

Window size and mode (options `width`, `height`, `fullScreen`, `borderless`), the actual display size, the font-size option, the number
of active players, `uiRenderOffscreen`, `uiRenderFPS`, `vsync`, `frameRate`, `uncappedFPS`.

## Outputs

The values of `getCore():getScreenWidth()` and `getScreenHeight()`; the event `OnResolutionChange`; the viewport rectangles.

## Rules

S1. **Screen size.** `getCore():getScreenWidth()` and `getScreenHeight()` return the width and height in pixels of the drawing area of
    the window (the interface frame, render-stage G6, has exactly this size). It starts as the window size at launch (`width` and
    `height` from the options, 1280 by 720 when there is no value, or the desktop size on a first start), and **every frame
    the engine sets it to the current size of the display** (the window's drawing area) after processing input. Source: class E (source
    only); probe B_scaling_getters (reads the values and compares them with the window size in the options).
S2. **Change event.** When the stored screen size differs from the new display size, the engine: stores it; re-creates the off-screen
    picture of the world at the new size (with the zoom levels from the option `zoomLevels2x`) and the off-screen interface picture
    (render-stage G12); fires `OnResolutionChange(oldWidth, oldHeight, newWidth, newHeight)` once with those four numbers;
    and marks each player's square-grid recalculation for 2 time units. Lua layouts listen to this event; elements keep their
    positions unless Lua moves them (the engine does not scale them), apart from the anchors of S3. Source: class E (source only);
    probe B_scaling_getters (registers an `OnResolutionChange` handler and reports the count; the harness can change the window).
S3. **Anchors.** An element with its `anchorLeft`, `anchorRight`, `anchorTop`, `anchorBottom` flags is repositioned when **its parent**
    changes its width or height (during the next update): with only the right anchor set (left off) the element moves by the width
    change; with left and right both set its width changes by the width change; the same for bottom and top with the heights. The
    element's own `onResize` Lua callback is then called with its new width and height, then its children are handled the same way.
    Defaults: left and top on, right and bottom off. A root element has no parent; the engine does not apply anchors to roots when the
    screen changes (Lua listens to `OnResolutionChange`). Setting a width or height to the same value does not trigger anything. Source:
    class E (source only); probe B_scaling_getters.
S4. **Window modes.** `fullScreen` true selects the display mode of the requested size with the best match: among the video modes of that
    exact width and height the mode with the highest refresh rate (and more bits per pixel), preferring the one equal to the desktop's
    colour depth and refresh rate; when no mode of that size exists, the mode whose width is closest (higher refresh breaks ties).
    `borderless` true (windowed only) makes the window the size of the primary monitor's desktop mode and not resizable. A plain
    window is resizable and its size is as requested. The resolution list for the options screen, `getCore():getScreenModes()`, is a
    Lua table 1..n of strings `"<w> x <h>"` (single spaces), made from the available video modes without duplicates, **cached in the
    file `screenresolution.ini` in the Lua cache folder** after the first call (later calls read the file, so the list does not
    follow a new monitor). `getCore():setResolution("<w>x<h>")` splits at `x`, changes the display mode (fullscreen state kept),
    updates the screen size and saves the options. Source: class E (source only for the mode choice); probe B_scaling_getters
    (`getScreenModes`).
S5. **No high-DPI scaling.** The engine reads the size of the window's drawing area in pixels and uses it as the interface size; it does
    not apply a content scale factor, so on a display with a system scale above 100 percent the interface is as small in physical size as
    on any display of the same pixel size. Mouse coordinates are in the same pixels (S6). Source: class E (absence of any scale code;
    source only).
S6. **Mouse position.** `getMouseX()` and `getMouseY()` are the mouse position in interface pixels, origin at the top-left of the window,
    x to the right, y downwards (the window system's bottom-left origin is flipped: `y = screen height - raw y - 1`). The values are whole
    numbers. `getMouseXScaled()` and `getMouseYScaled()` are the same values multiplied by player 0's current zoom and cut: they are for
    picking in the world, not for the interface. `setMouseXY(x, y)` moves the cursor. Elements receive mouse positions in screen
    coordinates and subtract their absolute position (drawing D1). Source: class E (source only); probe B_scaling_getters (after
    `P.mouse(x, y)` reads the getters back).
S7. **World zoom and the interface.** The world frame uses the zoom of the player (final-pass S2, projection); the floating-text frame and
    the interface frame always use zoom 1 (render-stage G3, G6), so elements and text keep their pixel size at every world zoom.
    `getCore():getZoom(player)` and the zoom option do not change interface sizes. Source: class E (source only).
S8. **Split screen.** With 2, 3 or 4 active players the world is drawn per player in the rectangles of render-stage G5, but the
    interface frame is **one** full-screen frame: roots are positioned by Lua in full-screen coordinates (using
    `getPlayerScreenLeft/Top/Width/Height(player)`); the floating text frame (world-anchored elements) is per player in the player's
    viewport (render-stage G3). `getCore():getOffscreenWidth(player)`/`getOffscreenHeight(player)` return the player's picture size: the
    screen width halved (integer division) when more than one player, the height halved when more than two. Source: class E (source
    only); probe B_split_viewport.
S9. **Built-in screen-dependent widgets.** The interface frame start calls a function that places the engine's own legacy widgets
    when they exist: the moodle panels at `x = width - (10 + panel width)` (width halved for player 0 when there is more than one
    player and for player 2), `y` = 24 with the clock hidden or 64 with it shown (only for players 0 and 1 in multi-player; players 2 and
    3 at half the screen height plus that); the clock at `x = width - 166` (clock size option 2) or `width - 91` (size 1) for one player,
    `width / 2 - 83` or `width / 2 - 45.5` otherwise, `y = height - 70` for several players; the speed controls at `x = width - own width - 10`
    (one player) or `width / 2 - own width - 10`, `y` the clock's y when it is alone and hidden else the clock's bottom plus 10. In the
    stock game these widgets are replaced by Lua (their visible flags are off or they are not created); not examined further. Source:
    class E (source only).
S10. **Texture limits.** Not scaled: textures are drawn at their pixel size (textures.md); there is no resolution-dependent texture set
     for the interface (the pack `UI2` is not a "2x" set: its sub-textures are drawn 1:1). The `2x` in the tile pack names refers to the
     tile art, not to the interface. Source: class E (source only) and class A (pack names).
S11. **Font-size option and layout.** The sizes of all text-bearing elements follow the font's line height (fonts-and-text F3, F16): at
     size level 5 the Small line height is 38, at level 1 it is 16, so a Lua layout that places elements by `getFontHeight(font)`
     scales by 2.4 across the option range, while elements with fixed pixel sizes (icons) do not scale. The `Real` level depends on the
     window height at the moment the fonts are built, not at the moment of a resize (F16). Source: class A, class E (source only).
S12. **Vsync and frame rate.** Option `vsync` (boolean, default false) turns the display's swap interval on or off when the window is
     created and whenever it is set from Lua (`getCore():setOptionVSync(bool)`). `frameRate` (24 to 244, default 60) is the frame cap used
     when `uncappedFPS` is false in the file; when `uncappedFPS` is true (default when the key is missing) the cap is off and the
     file is rewritten with `uncappedFPS=false` and `frameRate=60` ([client-options](../data/client-options.md) I4). Neither changes
     what a frame looks like; they change how often frames are built, and with vsync on the picture is presented at the display's
     refresh rate. The interface itself runs at the frame rate, limited by `uiRenderFPS` when the off-screen interface picture is on
     (render-stage G12). Interface fade lengths count in frames: `FadeIn(seconds)` is `seconds * 30 * (frame lock / 30)` update
     ticks, so with `frameRate=60` a fade of 1 second takes 60 ticks; the unit of "tick" is one interface update. Source: class E
     (source only); probe B_scaling_getters (reads `getOptionVSync`, `getOptionUIRenderFPS`, `getOptionUIFBO`).
S13. **Off-screen interface picture.** See render-stage G12: the option `uiRenderOffscreen` (default true) and `uiRenderFPS` (10 to 120,
     default 60): the interface is redrawn into a screen-sized picture at most that many times per second and laid over the world; a
     frame without a redraw shows the previous interface picture. Resizing the window re-creates the picture (S2). With the option off,
     or when graphics support for off-screen pictures is missing (safe mode), the interface is drawn straight onto the screen each frame.
     Source: class E (source only); probe B_ui_offscreen.

## Quirks

Q-modelist (the resolution list is cached in a file and never refreshed, S4); Q-noanchorroot (screen changes are not applied to roots by the
engine, S3); Q-realheight (the automatic font size reads the height at font-build time, S11). Registry rows at merge.

## Ranges and edge cases

* Screen sizes below the 1280 by 720 default: allowed; layouts are Lua's concern. Very large sizes: the off-screen pictures grow with them.
* `OnResolutionChange` fires inside the frame loop, before the draw of that frame (S1 happens before the frame is built).
* A size change by `setResolution` while in a game: the world picture and the interface picture are re-created at once; fonts are
  not rebuilt.
* On the dedicated server there is no screen: sizes are the configured 1280 by 720 defaults and no event fires.

## Randomness

None.

## Lua-visible API

`getCore():getScreenWidth()`, `getScreenHeight()`, `getScreenModes()`, `setResolution(text)`, `setResolutionAndFullScreen(w, h, fullscreen)`,
`isFullScreen()`, `getOptionBorderlessWindow()`, `getOptionVSync()`, `setOptionVSync(bool)`, `getOptionUIFBO()`, `getOptionUIRenderFPS()`,
`getOptionFontSize()`, `getOptionFontSizeReal()`, `getOptionClockSize()`, `getOffscreenWidth(player)`, `getOffscreenHeight(player)`,
`getOffscreenTrueWidth()`, `getOffscreenTrueHeight()`, `getZoom(player)`, `getMinZoom()`, `getMaxZoom()`, `getOptionZoomLevels2x()`;
`getPlayerScreenLeft/Top/Width/Height(player)`, `getNumActivePlayers()`, `getMouseX()`, `getMouseY()`, `getMouseXScaled()`, `getMouseYScaled()`,
`setMouseXY(x, y)`, `Events.OnResolutionChange`, `getAverageFPS()`; on elements: `setAnchorLeft/Right/Top/Bottom`, the matching `isAnchorLeft/Right/Top/Bottom`, `onResize`,
`setWidth`, `setHeight`, `setWidthSilent`, `setHeightSilent`, `ignoreWidthChange`, `ignoreHeightChange`.

## Harness

`ui_scaling` (none yet): `B_scaling_getters.lua` prints the getters above, the option values, `getScreenModes`, the player rectangles for the
active player count, the mouse getters after `P.mouse`, and counts `OnResolutionChange` events over the run; `B_split_viewport.lua`,
`B_ui_offscreen.lua`. The harness changes the window size between two runs (the stock client at 1280 by 720 and at 1920 by 1080) and
compares: the getters, the event arguments, the fonts chosen by the automatic size level, and a picture of a fixed panel (unchanged size).

## Examined / not examined

Examined: the screen size setters and getters, the display mode code, the resolution list, the font-size real level, the mouse getters, the
anchor code of the element class, the player rectangles, the off-screen picture timing. Not examined: the options screen code (Lua), the
window system calls themselves (position, minimum window size, icon, focus loss), borderless-window placement on multi-monitor setups,
the effect of the operating system's scale setting on the reported size (S5 is an absence in the code), the platform differences
(macOS wheel options), the debug viewport mode, touch input.

## Oracle confirmation

Run `s1-probes-20261108T041734Z-fdcc77`, checker `tests/oracle/ui/check_B.py`.

Confirmed: S1 (`getScreenWidth()` and `getScreenHeight()` are 1280 and 720, the size of the 1280 by 720 frame); S3 (a parent resized from 200 by 100 to 260 by 140: the right-anchored-only child moves from x = 10 to 70, the left and right anchored child is 100 wide instead of 40, the
bottom-only anchored child moves from y = 10 to 50, the all-anchored child becomes 100 by 60, the default child stays at 10, 10 with size 40 by 20); S4 (`getScreenModes()` returns 16 strings of the form `320 x 200` ... `1280 x 720`, no duplicates, in the order of the video modes, first the smallest);
S6 (`getMouseX()` is exactly the injected x for x = 200, 0 and 1279; `getMouseXScaled` and `getMouseYScaled` equal the unscaled values at zoom 1; `getMouseY()` read back 149, 0 and 718 for injected rows 150, 0 and 719: one less than the injected row except at row 0, which
is the flip `y = height - raw - 1` applied to a pointer placed by the harness; the offset itself is the harness's convention, not a rule of the engine); S8 for one player (`getOffscreenWidth/Height(0)` 1280 and 720, true size 1280 by 720); S12 (defaults: `uiRenderOffscreen` true,
`uiRenderFPS` 60, vsync false, clock size 2, zoom 1, `lockCursorToWindow` false).

Not observed (source only): S2 (the window was never resized: 0 `OnResolutionChange` events in 60 frames), S4 mode choice and the cached `screenresolution.ini`, S5, S7, S8 with more than one player, S9, S10, S11 (other font levels), S13 (see render-stage G12).

## Rules added by the call census (round 3)

Source for all: class E (source only) unless marked; probe `B_names_census.lua` and `B_screen_to_iso.lua`.

S14. **Default zoom levels.** `getCore():getDefaultZoomLevels()` returns an `ArrayList` of whole percents, in this order: 250, 225, 200, 175, 150, 125, 100, 75, 50, 25 (the world zoom factors 2.5 down to 0.25 times 100, rounded). The list in the option `zoomLevels2x` ([client-options](../data/client-options.md) C5, C6) replaces it for the options screen; an empty option means "all of these". This is the world zoom, not an interface scale (S7). Observed in the census menu trace: 2 calls.
S15. **Performance settings read by the options and the interface** (`getPerformance()` returns the single settings object; the values are plain numbers):
     * `getUIRenderFPS()` is the option `uiRenderFPS` when the off-screen interface picture is on (render-stage G12), else the frame rate lock (`frameRate`, default 60); **it reads the live state, not the option alone**, so it changes while a game that uses the off-screen picture is entered and left.
     * `isFramerateUncapped()` is the stored `uncappedFPS` flag; `SystemDisabler.getUncappedFPS()` is a separate switch, **false** unless an engine-level override sets it, that the options screen reads to hide the frame-rate controls.
     * `getFogQuality()`/`setFogQuality(n)`: stored value, `n` clamped to 0..2 on set (default 0). `getViewConeOpacity()`/`setViewConeOpacity(n)`: clamped to 0..5 on set, default 3. `getPuddlesQuality()`/`setPuddlesQuality(n)`: stored, any value outside 0..2 becomes 0. `getWaterQuality()`/`setWaterQuality(n)`: stored as given (not clamped). `getLightingFPS()`/`setLightingFPS(n)`: `n` clamped to 1..120 on set. The numbers are copied into and out of `options.ini` as in [client-options](../data/client-options.md) I4.
S16. **Screen to world conversion** (`screenToIsoX(player, x, y, z)` and `screenToIsoY(player, x, y, z)`, global functions, floats): with `zoom` the player's current world zoom, `sx = x` minus the left edge of the player's rectangle and `sy = y` minus its top edge (`getPlayerScreenLeft(player)` and `getPlayerScreenTop(player)`, render-stage G5), then `sx` and `sy` are multiplied by `zoom` and **cut to whole numbers** (toward zero), the camera's offsets of that player are added (`px = sx' + offX`, `py = sy' + offY`), and `X = (px + 2 py) / 128 + 3 z`, `Y = (px - 2 py) / (-128) + 3 z`. So one screen pixel moves X by 1/128 and 2/128 and the floor `z` adds 3 tiles to both (floor z projects 3 tiles up-left per level; compare [projection](../render/projection.md): 64 and 32 pixels per tile, 192 pixels per floor). Used 4,700 times per frame in a world frame by the mouse picking. Probe B_screen_to_iso.
S17. **Clamp helpers.** `PZMath.clampFloat(v, min, max)` and `PZMath.clamp_01(v)` are plain clamps (`clamp_01` = clamp to 0..1); the census shows 20,000 `clampFloat` calls per second in the inventory screen (layout code). Probe B_names_census.

### Names found by the call census (options, core, screen and performance)

| Name | Disposition |
|---|---|
| `Core:getDefaultZoomLevels` | S14 |
| `PerformanceSettings:getUIRenderFPS/getFogQuality/getLightingFPS/getPuddlesQuality/getViewConeOpacity/setViewConeOpacity/getWaterQuality/isFramerateUncapped`, `SystemDisabler.getUncappedFPS` | S15 |
| global `screenToIsoX`, `screenToIsoY` | S16 |
| `PZMath.clampFloat`, `PZMath.clamp_01` | S17 |
| `Core:setIsSelectingAll` | not behaviour: stores a flag (`isSelectingAll()` reads it back); no engine code consumes it, the shipped Lua uses it to mark a select-all drag in the inventory |
| `Core:getDebug`, global `getDebug`, `isDebugEnabled`, `isDemo`, `isQuitCooldown`, `isSystemMacOS`, `isMultiplayer`, `getFileSeparator`, `fileExists`, `typeof`, `instanceof`, `isTable` | not behaviour of the interface (Lua utility, platform and mode queries; `getDebug` is false in the release) |
| `Core:getBulletVersion`, `getMicVolumeError`, `getMicVolumeIndicator`, `getServerVOIPEnable`, `setTestingMicrophone`, `isDedicated`, `setSelectedMap` | audio, network and game setup: other areas |
| `SandboxOptions:*`, `getSandboxOptions`, `WorldGenUtils:*`, `WorldMapSettings:getFileVersion`, `ErosionConfig`, `ErosionSeason`, `MapGroups`, `BasementsV1` | world simulation and setup getters, not researched in this share |

## Oracle confirmation, sized runs (round 3)

Runs `s4-size1024x768-20261108T045213Z-2d66eb, s4-size1920x1080-20261108T045100Z-07aa12` (window 1024 by 768 and 1920 by 1080; probes B_scaling_getters, B_font_metrics, B_text_draw, B_wrap_text, B_scale_filter, B_draw_offset, B_ui_offscreen_10), checker `tests/oracle/ui/check_B.py`, outputs `.local/ui-work/check_B_run3_*.txt`. The game starts with a 640 by 480 window (log line `Initial resolution 640x480`) and the harness then changes the size to the option value (log line `Screen resolution changed from 640x480 to ...`), so the fonts were built at 640 by 480.

Confirmed: S1 (`getScreenWidth/Height` equal the run size: 1024 by 768, 1920 by 1080; the size is the window's size after the change); S4 (`getScreenModes` has 15 and 28 entries and contains the run's own size as its last entry); S11 and F16 (`getOptionFontSizeReal` is 1 at height 768 and **2 at height 1080**: the formula's first step; the fonts in use stay at level 1 in both runs: Small/Medium/Large line heights 16/23/26 although the option now says 2: **resizing the window does not rebuild the fonts**, as S11 says); S6 (x exact in both runs, y one less than the injected row; `getMouseXScaled/YScaled` are x and y multiplied by player 0's world zoom and cut: at 1920 by 1080 the zoom is 0.666667 and 200, 149 give 133, 99); S3 and S12 as before (defaults); G12 (redraw counts as in the first sized run); D13 at 1024 by 768.

Observed and not explained by a rule yet: **at 1920 by 1080 the world zoom of player 0 is 0.666667 (= 720/1080) and the world picture stays 1280 by 720** (`getOffscreenWidth(0)` 1280, `getOffscreenHeight(0)` 720, true size 1920 by 1080) while at 1024 by 768 and at 1280 by 720 the zoom is 1 and the picture has the screen size. The interface frame is the full window in all runs (shots at the window size); only the world picture and the world zoom change. Source of the rule (a size cap of the world picture): not read; open question in `questions-B.md`.

Not observed: S2 (the change happens before the probes run, so no `OnResolutionChange` is counted inside a probe; the log shows the change), S8 with more than one player, S5 (a display scale factor).

## Oracle confirmation, series 5 (round 4)

Run `s5-probes-20261108T050658Z-7998f0` (probe B_screen_to_iso in the menu context with one player, zoom 1): S16 confirmed: `screenToIsoX(0, x, y, 0)` and `screenToIsoY` give 10759 and 10270 at (0,0) (the camera offsets of the menu); a step of 128 pixels in x adds +1 to X and -1 to Y; a step of 64 pixels in y adds +1 to both; (640.9, 360.9) gives the same as (640, 360) (10769.625, 10270.625: the fractions are cut); floors 1 and 2 add 3 and 6 to both; (-5.5,-5.5) acts as (-5,-5). The sized runs of series 5 (1024 by 768, 1920 by 1080) give the same numbers as series 4 (checked by `check_B.py`): no new contradiction. Still source only: S14, S15, S17 (the probe `B_names_census` stopped at the halo colours with a Lua error; fixed, rerun).

## Oracle confirmation, series 6 (round 5)

Run `s6-probes-20261108T051831Z-a65a3e` (B_names_census): S14 confirmed (`getDefaultZoomLevels()` gives 250, 225, 200, 175, 150, 125, 100, 75, 50, 25); S15 confirmed (defaults read: `getUIRenderFPS` 60 with the off-screen picture on, `getFramerate` 60, `isFramerateUncapped` false, `SystemDisabler.getUncappedFPS` false, fog quality 0, view cone opacity 3, puddles quality 0, water quality 0, lighting FPS 15; setters: fog 7 gives 2 and -3 gives 0, view cone 9 gives 5 and -1 gives 0, lighting FPS 500 gives 120 and 0 gives 1, puddles 5 gives 0); S17 confirmed (`PZMath.clampFloat(5,0,1)` 1, `(-5,0,1)` 0, `(0.5,0,1)` 0.5; `clamp_01(1.5)` 1, `(-1.5)` 0, `(0.25)` 0.25; with min above max, `clampFloat(3, 4, 2)` gives 4, the minimum).

## Final counts (after series 6)

Ledger rows of this spec (`.local/ui-work/ledger-B.tsv`): 17 rows, 10 verified by the oracle (`tests/oracle/ui/check_B.py`), 2 partly observed, 5 still source only. The rules that stay source only are those listed as "Not observed" in the Oracle confirmation sections above; the reason for each is a missing fixture (no world frame, one player, no save, no resize inside a run), a probe that has to be rerun, or a quantity that Lua cannot read or a picture cannot show.
