# World map and minimap: the view (panes, projection, zoom, pan, settings)

Ledger ids: map.pane.001, map.projection.001, map.zoom.range.001, map.zoom.step.001, map.zoom.anim.001, map.pan.001,
map.transition.001, map.basezoom.001, map.bounds.001, map.minimap.001, map.minimap.input.001, map.worldmap.input.001,
map.settings.file.001, map.settings.options.001, map.keys.001
Tier: exact for the numbers (projection, zoom, ranges), free for the timing of the animations (measured, tolerance stated)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The in-game map is one engine element, a map pane, that the shipped Lua creates in two forms: the full-screen **world map**
(key `M`, a sidebar button, or the radial menu) and the small **minimap** panel that follows the player. Both are the same
engine element; the Lua decides the data files, the style, the options, the size and the input handling, and calls the pane's
Lua-visible API (`spec/ui/map-api.md`). This spec states what the pane does with those calls: how a world position becomes a
pixel of the pane, what zoom means, how the view moves and animates, what is clamped and what is not, and what the Lua panels
around it do. What is drawn inside the pane is `spec/ui/map-render.md`; the data it draws is `spec/ui/map-data.md`; what the
player knows of the map is `spec/ui/map-knowledge.md`. General element, mouse and joypad rules (focus, capture, anchors,
stencil, drawing helpers) are the UI specs (`spec/ui/input.md`, `spec/ui/joypad.md`); this spec only names where the map relies on them.
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/map-view.md`. Measurements: `tools/oracle/map_screens.py` (mod
`tools/oracle_mod/client_mods/pzr_maps`), checkers `tests/oracle/map/check_view.py`.

## Inputs

- The pane's size W by H in pixels (the world map is the whole window; the minimap is square, see M1) and its position.
- The pane's map: the data files and image pyramids it was given, its bounds in squares (set by Lua), the style layers.
- The view state: centre (a world position in squares, fractional), zoom (a decimal "zoom level", see Z1), and the option
  `Isometric` (default true).
- Lua calls (centreOn, zoomAt, setZoom, transitionTo ...) and the frame time.

## Outputs

For a given view state the pane gives the Lua the mapping between world positions and pane pixels (`worldToUIX`, `uiToWorldX` ...),
and draws the picture. The mapping is the one the picture is drawn with.

## Rules

### Projection and scale

**Z1. Zoom level and scale.** The view's zoom is a decimal number `z`. One world square is `s` pixels long on the map's own axis,
with `s = 2^z * H / 40075016.68557849` (H is the pane height in pixels; the constant is the Earth's circumference in metres: the
map uses the web-map convention with one square standing for one metre). `getWorldScale()` returns this `s` for the displayed zoom.
At `z = 12`, `H = 720`: `s = 0.07359` px per square; at `z = 18`: `4.7096`; at `z = 19` (the minimap's start zoom, inner pane H = 204): `2.6689`.
Because H appears in `s`, the same zoom level shows the same number of squares for a pane of any height only if H is equal; a
taller pane shows proportionally fewer squares at the same zoom (the map fills H pixels with `H / s = 40075016.7 / 2^z` squares).
Source: class E read, confirmed by oracle `proj` (run mapData; `tests/oracle/map/check_view.py` sections Z1, P1/P2: scale relative difference 8e-9, positions 0.0005 px; also the pane sizes 640x480 and 1920x1080 of run mapShots).

**P1. Flat view (`Isometric` false).** With centre (cx, cy), a world position (x, y) is at pane pixel
`ux = W/2 + (x - cx) * s`, `uy = H/2 + (y - cy) * s`. +x is to the right, +y is down the screen. `uiToWorldX/Y` is the inverse.
Source: class E read, oracle `proj` (flat rows).

**P2. Isometric view (`Isometric` true, the default of the world map, the minimap and every stock pane except the loot map panes).**
`ux = W/2 + s * (dx - dy) / sqrt(2)`, `uy = H/2 + s * (dx + dy) / (2 * sqrt(2))` with `dx = x - cx`, `dy = y - cy`. This is the flat view
turned by 45 degrees about the vertical axis and then tilted by 60 degrees from the viewer (x grows to the lower right, y to the
lower left): a square is a diamond twice as wide as high, `s * 0.7071` px across per square along each axis. The inverse maps a pixel
to the point of the ground plane under it. Source: class E read; oracle `proj` (iso rows).

**P3. Depth clipping.** In the isometric view anything whose scene depth (`0.612 * s * (dx + dy)`) is beyond +-2000 is clipped.
Not reachable at the allowed zoom range for a window up to 1080 px high (largest depth at zoom 18 over a 2000-square span is
below 2000); recorded for completeness. Source: class E read only (not observable without a pane of unusual size).

**P4. Change of projection.** Switching `Isometric` does not jump: the model view blends between the two orientations by a spherical
interpolation over 175 ms. The blend is applied to the same centre and zoom. `getBoolean("Isometric")` changes at once.
Source: class E read; oracle none (the blend was only waited out: `proj` rows are taken 200 frames after the switch; `source-only`).

**P5. Origin.** `worldOriginX/Y()` return the pane position of world square (0, 0) under the current view (the same mapping as
P1 or P2). Symbols are laid out relative to it. Source: class E read; oracle `proj` (origin field).

### Zoom range

**Z2. Base zoom (the lowest zoom, "zoomed all the way out").** With the map's bounds (width Wm and height Hm in squares): first
`z0 = log2(40075016.68557849 / Hm)` (the zoom at which the map's height fits the pane height). If the map is then wider than the pane
(`Wm * s(z0) > W`) the zoom is instead `log2(40075016.68557849 * H / (Wm * W))`. If option `ClampBaseZoomToPoint5` (default true) is on,
`z0` is rounded down to a multiple of 0.5. The base zoom is `max(z0, 12.0)` unless option `InfiniteZoom` is on, when it is `z0`.
For the stock world (the map's bounds are the meta grid, 501 by 501 cells: Wm = Hm = 128,256, `map-data.md` D4) `z0` is at most `log2(40075016.7 / 128256) = 8.29`, rounds down to 8.0 and the floor makes the base zoom **12.0 for every pane size**: the zoomed-out view of the stock world map shows only part of the world (at z = 12 and H = 720 the 128,256-square world is 9,438 px high in the flat view). The formula matters
for small maps: a loot map of 880 by 730 squares has `z0 = log2(40075016.7 / 730) = 15.74` and a base zoom of 15.5 (15.74 with `ClampBaseZoomToPoint5` off, which the overlay pane sets), and for panes with `InfiniteZoom` (the spawn-selection map; the stock pane with it on gets base zoom 8.0, oracle `clamp`). `getBaseZoom()` returns it. Source: class E read; oracle
`basezoom` (eight pane sizes).

**Z3. Maximum zoom.** Default 18. `setMaxZoom(z)` stores `clamp(z, 0, 24)`; `getMaxZoom()` returns 24 when `InfiniteZoom` is on, else the
stored value. The minimap pane sets 20; the loot-map overlay pane sets 24. Source: class E read; oracle `clamp`.

**Z4. Clamping.** `setZoom(z)`, `zoomAt` and `transitionTo` clamp the zoom into `[base, max]`; `setZoom` takes effect at once (the displayed
zoom equals the stored zoom), `zoomAt` and `transitionTo` animate. `resetView()` sets zoom to the base zoom (12.0 when the pane has no
area) and the centre to the middle of the map bounds. Source: class E read; oracle `clamp`.

**Z5. Steps.** `zoomAt(x, y, delta)` truncates `delta` to a whole number and changes the **target** zoom by `-delta / 2`, then clamps it to `[base, max]`. The engine
never reads the mouse wheel: the shipped Lua passes the wheel's value (one notch is 1 in magnitude; a wheel turn away from the user, which zooms in, passes -1), so one
notch moves the target by half a zoom level; the world map's "+" and "-" buttons call `zoomAt(w/2, h/2, -2)` and `(+2)` (one whole level in or out); the minimap's "+" and "-" call
`-1` and `+1` (half a level); the joypad triggers one whole level per press. Source: class E read, Lua; oracle `zoomanim` (target after each call).

**Z6. Zoom anchor.** `zoomAt(ux, uy, del)` remembers the world position under pane pixel (ux, uy) (coordinates truncated to whole
pixels) and keeps that world position under that pixel during the animation. The minimap zooms about its centre. Source: class E read;
oracle `zoomanim` (world position under the anchor pixel stays within 0.5 square during the animation).

**Z7. Smooth zoom.** While the displayed zoom differs from the target, each frame moves it toward the target by `dt * m` where
`dt = frame milliseconds / 750` and `m = diff / 0.25` when `diff > 0.25` (diff = distance still to go), else 1; it never passes the
target. So it approaches exponentially (time constant 187.5 ms) while more than a quarter level away, then linearly at 4/3 level
per second. After moving, the centre is recomputed so the anchor stays put (Z6). Source: class E read; oracle `zoomanim` (per-frame
zoom, fitted rate within 5 percent).

### Panning

**V1. Centre.** `centerOn(x, y)` sets the centre to (x, y) (fractions kept). It is **not clamped** to the map bounds: the centre may be
anywhere, including outside the map (`getCenterWorldX()` returns exactly what was set). `moveView(dx, dy)` adds `(int)dx`, `(int)dy`
(truncated toward zero) to the centre. When a zoom animation is in progress `centerOn` also moves the zoom anchor to the new centre
and the pane middle. Both calls do nothing if the pane has neither data files nor image pyramids. Source: class E read; oracle `clamp`.

**V2. Drag.** The Lua panes pan by remembering the world position under the pointer at button press and calling `centerOn` so that the
same world position stays under the pointer (using `uiToWorld*` with the zoom and centre saved at the press). A drag counts only after the pointer
has moved more than 4 pixels in either axis from the press; a release without such movement is a click (the minimap toggles the world map,
the world map selects a print-media or stash icon). Source: class E read, Lua.

**V3. Transition.** `transitionTo(x, y, z)` (only once the data is loaded or an image pyramid exists) interpolates the centre and the zoom
from their current values to (x, y) and `clamp(z, base, max)` over **600 ms**: with `t = elapsed / 600`, the blend factor is `f(t) = 2 t^2` for
`t < 0.5` and `1 - 2 (1 - t)^2` for `t >= 0.5` (slow start, fast middle, slow end), applied to the centre and the zoom alike; at 600 ms the target
is set exactly and the animation ends. The displayed zoom equals the target zoom during a transition (no separate smooth-zoom). The world map's "C" key
and button call it with the player's position and the current zoom. Source: class E read; oracle `transition` (per-frame centre and zoom, curve fitted).

**V4. Displayed area.** `setDisplayedArea(x1, y1, x2, y2)` centres on the middle of the rectangle and sets the zoom (as `setZoom`, clamped by Z4): for a pane with `H <= W`, `z = log2(40075016.68557849 / (y2 - y1))` (the rectangle's height fills the pane height);
for a taller pane the formula is `z = log2(40075016.68557849 * (x2 - x1) / W^2)` (the metres-per-pixel is taken as the inverse of the right ratio, quirk Q189: a portrait pane does not show the rectangle's width across it). Source: class E read; oracle `clamp` (displayedArea row, landscape pane only).

### The two panes

**M1. Minimap.** The Lua creates it only when the sandbox option `Map.AllowMiniMap` is true (default **false**) and the world map is
allowed (`Map.AllowWorldMap`, default true). It is a panel of `(Hsmall + 6) * 6 + 10 * 7 + 6` pixels square (`Hsmall` the height of the small UI
font, 16 px at the default font size option, `spec/ui/fonts-and-text.md` F4: 22 * 6 + 76 = **208** px), with an inner map pane inset by 2 px on each side, a 2 px border (colour 0.4 grey) and a black
background of alpha 0.8. It sits at the bottom-right of the player's screen: 10 px from the right edge, 100 px above the bottom edge (the
panel's bottom). While the mouse is over it (or the title bar or its dragging) a title bar appears above and a button row ("M" world map, "-", "+",
settings, "X" close) below it, growing the panel. Dragging the title bar moves the panel (kept inside the player's screen); that position is saved
with the window layout as `userPosition`. The inner pane: data files from every map folder's `worldmap.xml` (not the forest file), image pyramids
not used (`ImagePyramid` false), options `HideUnvisited` true, `Players` true, `Symbols` false, `MiniMapSymbols` true, V1 style (no pyramid layer,
no text layers); start zoom 19; maximum zoom 20; follows the player (or the vehicle the player drives): every frame the centre is set to the
player's position unless the user is dragging it. Source: class E read, Lua (ISMiniMap); oracle `minimap` (screenshots, pane geometry).

**M2. Minimap input.** Wheel: `zoomAt(width/2, height/2, del)` (Z5). Left drag pans (the centre then stops following until the next frame:
the follow rule is applied every frame, so the pan snaps back unless the button is down). A click without drag toggles the world map. The
settings button toggles a panel with the options `Isometric`, `Symbols` (and `RemoteSymbols` on a server; with debug mode on or an
admin on a server the panel lists all options). Right click: in debug mode a teleport entry. Source: class E read, Lua.

**M3. World map.** `ISWorldMap.ShowWorldMap(playerNum, centerX, centerY, zoom)` (the timed action `ISReadWorldMap` of 50 ticks, 1 for instant
actions, calls it on completion) creates one full-window pane (once; later calls re-show it), loads the data (all `worldmap-forest.xml`
and `worldmap.xml` of every map folder, highest priority first, each folder followed by its image pyramids), bounds from the world's
meta grid, streets from every `streets.xml`, the V3 style plus the "paper" overlay, default annotations; sets `HideUnvisited` true,
`Players` true; then `resetView()`, centres on the player at zoom 18 (or on the asked place), then restores the saved settings (M5). It
blocks character movement while open, pauses the game in single player when the option `mapViewPause` is on, and `ISWorldMap.HideWorldMap`
/ key `M` / `Esc` / the toggle-UI key close it and save the view. It is refused when the sandbox option `Map.AllowWorldMap` is false, in the
tutorial, or when the player cannot read the map for lack of light (sandbox `Map.MapNeedsLight` default **true**: too dark to read, unless the
player is in a vehicle with a live battery or holds a lit torch, or the player is an admin or the game is in debug mode). Source: class E read, Lua.

**M4. World map controls.** Left drag pans (V2); wheel zooms about the pointer (Z5, Z6); buttons (bottom right, 48 px squares with 10 px gaps): options,
"+", "-", perspective (Isometric toggle), "C" centre on the player (V3), "S" markings panel, "P" print-media and stash icons, "?" forget (asks for
confirmation, then clears the user's annotations and the knowledge grid and tells the server), close. Keys while open: `C` centre, `S` symbols
panel, `Esc` or the toggle-UI key close. Joypad: triggers zoom one level, stick or d-pad pans at `500 / s` squares per second in screen axes
(snapped to whole squares), with the isometric axes remapped so up on the stick moves up the screen. A cross mark is drawn at the pane centre
for a joypad or a second player. Source: class E read, Lua (ISWorldMap).

**M5. Saved settings.** `WorldMapSettings.getInstance()` keeps the options below in a text file `InGameMap.ini` in the current save (version 1; read at first use,
written by `save()` when the world map closes and when the minimap's settings change). Options and defaults (min, max where numeric): `MiniMap.Zoom` 19
(0..24), `MiniMap.Isometric` true, `MiniMap.ShowSymbols` false, `MiniMap.StartVisible` true, `MiniMap.TerrainImage` false; `WorldMap.CenterX` 0,
`WorldMap.CenterY` 0 (unbounded), `WorldMap.HighlightStreet` true, `WorldMap.Isometric` true, `WorldMap.LargeStreetLabel` true, `WorldMap.PlaceNames` true,
`WorldMap.Players` true, `WorldMap.ShowPrintMedia` false, `WorldMap.ShowStreetNames` true, `WorldMap.ShowSymbolsUI` true, `WorldMap.Symbols` true,
`WorldMap.TerrainImage` false, `WorldMap.Zoom` 0 (0..24; a value of 0 means "never saved by the world map": the restore does nothing). `save()` does nothing when
the game is not saving; the restore is ignored unless the file version is 1. An unknown or unreadable line is skipped. File format: `spec/ui/map-knowledge.md` section Files.
Source: class E read; oracle `settings` (values listed, file written and read back).

**M6. Keys and options.** Key binding `Map` (default `M`, action "Toggle Map"): a press shorter than 500 ms toggles the world map; held 500 ms or more
opens a radial menu with "world map" and (if a minimap exists) "minimap" entries. Client option `mapViewPause` (default true, single player only);
`worldMapBrightness` (0..1, default 1) darkens the panes: a black rectangle over the pane of alpha `1 - lerp(0.2, 1.0, brightness)` is drawn before the
pane's own picture's overlay (so at brightness 1 nothing, at 0 alpha 0.8); `colorblindPatterns` (default false) makes the stock Lua re-apply the style with pattern textures on the building layers (`ScreenPixel` scaling 4, `map-render.md` S5) and the legend with pattern pictures; `autoRevealPrintMediaMapLocations` (default false) is a gameplay flag
read by the print-media Lua (see `spec/ui/map-knowledge.md`). Server options: `MapRemotePlayerVisibility` (1..4, default 1). Sandbox: `Map.AllowMiniMap`
false, `Map.AllowWorldMap` true, `Map.MapAllKnown` false, `Map.MapNeedsLight` true. Source: class E read, Lua, data (`spec/data/client-options.tsv`,
`spec/data/sandbox-options.tsv`, `spec/data/server-options.tsv`).

**M7. Spawn selection map.** The new-character spawn screen (main menu) makes a pane of its own with `ClampBaseZoomToPoint5` off, `InfiniteZoom` on, `Isometric` off, `ImagePyramid` on, an image pyramid
(`spawnSelectImagePyramid.zip` of the chosen map folder; only one is used), bounds `0..(pyramid width) x 0..(pyramid height)` in squares, a base zoom that follows from the bounds with no 12.0 floor, and moves the view with
`transitionTo` when a spawn point or region is picked and with the same drag, wheel and trigger rules as M3/M4. It is a plain use of the pane API; nothing in the engine is special to it. Source: class E read, Lua.

**M8. Atom map element.** The engine also has an atom-UI element that wraps a pane (`AtomUIMap`, Lua-visible class, `getMapUI()`, `revealOnMap()` marking the pane's whole bounds known): its pane is created with no stencil clipping, `ClampBaseZoomToPoint5` off, `Isometric` off,
`WorldBounds` off, `Features` off and `ImagePyramid` on, and is placed over the atom's rectangle every frame. The shipped Lua never creates one (no call site in `media/lua`), so it is `unspecified` beyond this. Source: class E read; grep.

## Ranges and edge cases

- A pane without data and without image pyramids: `worldToUIX/Y` and `uiToWorldX/Y` (the two-argument forms) return 0; `centerOn`, `moveView`, `zoomAt`
  are ignored; `setZoom` still applies.
- A pane of zero width or height is not drawn and its matrices are not updated.
- The three-argument forms `uiToWorldX(ux, uy, zoom, cx, cy)` use the **current** projection tilt and the given zoom and centre. The Lua drag uses them with the zoom
  and centre saved at the press, so dragging keeps working while the displayed zoom still animates.
- `getZoomF()` is the displayed (animating) zoom, not the target.

## Randomness

None.

## Lua-visible API

`spec/ui/map-api.md`.

## Harness

`tools/parity/map_view` (proposed): replays the oracle's `proj`, `basezoom`, `clamp`, `zoomanim`, `transition` rows against the engine's pane; the pixel
agreement of the drawn picture is `spec/ui/map-render.md`.
