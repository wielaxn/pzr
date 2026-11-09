# UI drawing primitives: rectangles, lines, textures, sub-rectangles, text placement, clipping

Ledger ids: ui.draw.*, ui.clip.*   (rows in the fragment `.local/ui-work/ledger-B.tsv`)
Tier: exact for the integer placement rules, the quantisation of colour and the clipping rules; the 3D model panel is statistical (a picture)
Oracle status: first run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_B.py`); rules marked "oracle" below were reproduced by it, rules
marked "source only" were not observable in that run (see "Oracle confirmation" at the end)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/drawing.md`

Written by a spec writer who read the decompiled source (class E) for the draw methods of the UI element class, the sprite
renderer, the quad builder and the blend styles, to learn which engine calls the shipped UI makes and what they do. The
shipped Lua was read only to see which engine methods it calls. Nothing is copied. Every number is either from a data file
(class A, marked) or class E only (marked "source only"); the probes `tests/oracle/ui/probes/B_*.lua` are written to
turn each "source only" into an observation.

## Behaviour

All interface drawing is done by Lua code calling draw methods on a UI element (`self.javaObject:DrawTexture...` from the
shipped `ISUIElement` wrappers) or calling the renderer directly. Each call is turned immediately into one coloured, optionally
textured quad (four vertices) that is appended to the list of the current frame; nothing is drawn at the time of the call. The
frame is drawn after the world, after the final screen pass and after the floating text (see [render-stage](render-stage.md)).
The engine has no rectangle, border, bar or panel primitive of its own for Lua: a filled rectangle is a quad without a texture;
a border is four thin rectangles drawn by Lua; a progress bar is rectangles. Engine widgets that exist in Java (the text entry
box, the nine-slice frame, the tooltip, the 3D character panel) are described at the end.

Coordinates are in pixels of the interface frame: x to the right, y downwards, origin at the top-left of the screen (or of the
player's viewport for floating text, see render-stage G3). A draw call gives coordinates relative to the element it is called
on; the engine adds the element's absolute position and its scroll offset and then, for most methods, cuts the result to
whole pixels.

## Inputs

The element the method is called on (its position, its parent chain, its scroll offsets, its visibility), the arguments
(texture or nil, numbers, colour), the texture's size and offsets (textures.md), the font (fonts-and-text.md), and the frame the
call is made in (render-stage.md).

## Outputs

Quads in the current frame's draw list, in call order. A Lua script observes nothing (no return value); the picture shows the
result.

## Rules

### Position

D1. **Absolute position of an element.** The absolute x of an element is the whole-number part (cut toward zero) of its own x
    plus the absolute x of its parent; if the parent has "scroll children" on and the element's "scroll with parent" is on
    (default on), the whole-number part of the parent's x scroll is added too. A root element has absolute x equal to the
    whole-number part of its own x. Same for y. An element's own scroll offset is **not** part of its absolute position; it
    is added per draw call (D2). Each level cuts separately, so a fractional x on a deep child is lost at every level.
    Source: class E (source only); probe B_draw_primitives.
D2. **Draw origin.** For all methods marked "cut" below, the position of the quad is `cut(x + absolute x + own x scroll)` and
    `cut(y + absolute y + own y scroll)`, where `cut` removes the fraction toward zero (so -0.5 becomes 0, 10.9 becomes 10, -10.9
    becomes -10), and the width and height are cut separately (`cut(w)`, `cut(h)`), never derived from the cut of the far
    corner. The own scroll is added before the cut. Source: class E (source only); probe B_draw_primitives.
D3. **No inherited alpha, tint or scale.** An element has no opacity, tint or scale of its own that the engine multiplies into
    its draws or its children's draws. The only alpha is the number passed to the draw call (Lua passes the alpha it wants,
    typically a field of the element or a constant). A child never combines its alpha with its parent's in the engine. The
    nine-slice frame widget has a colour with alpha of its own (D35) and that is the one engine-held alpha. Source: class E
    (absence of any such field; source only); probe B_alpha_blend.
D4. **Visibility check.** Methods marked "V" draw nothing when the element they are called on has its own visible flag off; the
    check is the element's own flag only, not its ancestors'. The text methods (D25 to D29), the 4-corner texture method
    (D13) and the polygon method (D23) do not check the flag. In normal rendering a hidden element's draw callbacks are not
    run at all (D40), so the difference shows only when Lua calls a draw method on a hidden element from elsewhere.
    Source: class E (source only).
D5. **Skip rules by position.** Methods marked "C" skip the call (no quad) when the cut top `t` of the quad satisfies
    `t + height < 0` (above the screen) or `t > 4096`; the text methods use `t + 100 < 0` and `t > 4096` (D25). There is no
    skip for the left or right edge and none for the bottom edge below 4096. Source: class E (source only); probe B_draw_primitives.

### Rectangles and colour

D6. **Filled rectangle** (a texture-less scaled draw; Lua passes nil as the texture; method `DrawTextureScaledColor`, also
    `DrawTextureScaledCol`) draws a quad of `cut(w)` by `cut(h)` pixels at the D2 origin, in colour `(r, g, b, a)`, with no
    texture. Flags: V, C (C only in the numeric-colour form; the form that takes a colour object has no skip). A rectangle
    with w or h cut to zero draws nothing visible. Negative w or h: the quad is built from x to x+w; **a negative width or height mirrors the rectangle**: it covers the pixels from `x + w` to `x - 1`
    (x = 130, w = -20 covers columns 110 to 129) and from `y + h` to `y - 1` (y = 10, h = -10 covers rows 0 to 9). Source: class E; oracle run
    s1-probes-20261108T041734Z-fdcc77 (probe B_draw_primitives, shot `draw_primitives`).
D7. **Zero alpha draws nothing.** A quad whose alpha, as given, is exactly 0 is dropped at the time of the call (no
    state change either). Any other alpha, however small, makes a quad. The texture-less four-corner rectangle method of the
    renderer drops a=0 the same way. Source: class E (source only); probe B_alpha_blend.
D8. **Colour quantisation.** Each of r, g, b, a is first limited to 0 to 1 (values outside are clamped: -1 becomes 0, 2 becomes 1,
    nil is an error in Lua) and then turned into a byte by `cut(value * 255)`. The byte is **truncated, not rounded**: alpha 0.5
    is 127, 0.1 is 25, 0.2 is 51, 0.999 is 254 and only exactly 1.0 gives 255. The colour is the same for the four corners
    except in the 24-number renderer entry points (corner colours, used by the four-corner texture draw D13 with equal values).
    Source: class E (source only); probe B_alpha_blend (screenshot of rectangles at alpha 0.1 steps against known colours).
D9. **Blending.** The default blend of the interface is the ordinary "over" blend: result = source colour times source alpha plus
    destination colour times (1 minus source alpha), per channel, where the source colour is the vertex colour times the
    texture colour (D10) and the source alpha is the vertex alpha times the texture alpha. In the stock configuration (the
    interface drawn into an off-screen picture, option `uiRenderOffscreen` true, see render-stage G6) the off-screen picture
    receives the same colour blend and its alpha channel is accumulated with "source alpha plus destination alpha times (1
    minus source alpha)"; the picture is later laid over the world with the "premultiplied" blend. The visible result equals
    drawing straight onto the screen up to one level of 255 of rounding. Source: class E (source only); probe B_alpha_blend.
D10. **Texturing.** A quad with a texture multiplies the texture's colour and alpha by the vertex colour and alpha (a white
    vertex colour leaves the texture unchanged). A quad without a texture is the vertex colour alone. The texture region is the
    texture's own sub-rectangle of its page (the trimmed image); the four corners take its corners in the order top-left,
    top-right, bottom-right, bottom-left. A texture that is not yet ready (still loading) produces no quad; a nil texture where a
    texture method is called produces a texture-less quad for the methods that accept nil (rectangles), nothing for the methods
    that read the texture's size first (D11, D12, D14 to D17). Source: class E (source only).
D11. **Draw a texture at its own size** (`DrawTexture(tex, x, y, alpha)`, `DrawTextureColor`, `DrawTextureCol`): the quad is
    placed at `cut(x + absolute x + own x scroll + texture offset x)` and the same for y, with the size of the texture's trimmed
    image (`getWidth`, `getHeight`; **not** the original frame size). The texture offsets (the trimmed-off margin at the left
    and top) are added, so a trimmed sprite appears where its untrimmed frame would put it. Tint (1, 1, 1) with the given alpha
    for the first form, the given colour for the other two. Flags V, C (skip when `t + texture height < 0` or `t > 4096`, with
    `t` cut from the y including the texture offset and scroll). A nil texture: the first form still runs with size 0 (nothing
    visible). Source: class E (source only); probe B_draw_primitives, B_texture_props.
D12. **Draw a texture stretched** (`DrawTextureScaled(tex, x, y, w, h, alpha)`, `DrawTextureScaledCol`): the quad is `cut(w)` by
    `cut(h)` at the D2 origin **without** the texture offsets; the trimmed image fills the whole box (a trimmed sprite is
    therefore stretched to the box, not placed in the box as its frame would be). The numeric-colour form of
    `DrawTextureScaledCol` has the C skip; `DrawTextureScaled` has none. Flags V. Source: class E (source only).
D13. **Four-corner texture draw** (`DrawTexture(tex, tlx, tly, trx, try, brx, bry, blx, bly, r, g, b, a)`, 13 arguments): the
    four corners are given in **screen** coordinates; the engine adds nothing (no element position, no scroll, no
    visibility check, no skip) and does not cut them. The texture is mapped corner to corner in the order top-left, top-right,
    bottom-right, bottom-left. Source: class E (source only); probe B_draw_primitives.
D14. **Draw scaled by one factor** (`DrawTextureScaledUniform(tex, x, y, scale, r, g, b, a)`): the offsets are scaled too:
    position = `cut(x + absolute + scroll + offset * scale)`; size = `cut(width * scale)` by `cut(height * scale)` of the trimmed
    image. Flags V; a nil texture draws nothing. Source: class E (source only).
D15. **Draw fitted in a box, keeping the aspect** (three methods, same arguments `(tex, x, y, w, h, r, g, b, a)`; all flag V, none
    has C; a nil texture draws nothing; all do nothing special when the texture size or the box is zero or negative and then
    draw the box as given, cut):
    * `DrawTextureScaledAspect`: factor = the smaller of `w / original width` and `h / original height` (the original,
      untrimmed frame size). The drawn size is the **trimmed** size times the factor (cut), centred on the box: the position is
      the box position minus half of the difference between the drawn size and the box size (not cut separately; then cut
      with the scroll like D2). The offsets are not used. So a trimmed icon is centred as if it were its trimmed image, and
      a frame with a large margin comes out smaller than the box.
    * `DrawTextureScaledAspect2`: the same with the factor taken from the trimmed size (so the trimmed image fills the box in
      one direction).
    * `DrawTextureScaledAspect3`: as the first but with the **larger** factor (cover: it overflows the box in one direction,
      without clipping).
    Source: class E (source only); probe B_draw_primitives (an icon in a box of unequal ratio).
D16. **Draw an icon in a box** (`DrawTextureIcon(tex, x, y, w, h, r, g, b, a)`): factor = the smaller of `w / original width` and
    `h / original height`; the trimmed image is drawn at size `cut(width * factor)` by `cut(height * factor)` at the **top-left of
    the box** plus the offsets scaled by the factor and cut separately (`cut(offset x * factor)`). With a zero-size texture or
    box it draws the box as given. Flag V. Source: class E (source only).
D17. **Partial icon draws** (fill bars made of a texture, used for fluid levels and similar):
    * `DrawTextureIconMask(tex, ratio, x, y, w, h, r, g, b, a)`: as D16 (same factor), but only the bottom part of the image is
      drawn: the ratio is first raised to at least 0.15 (a nearly empty level still shows 15 percent); the drawn height is
      `cut(box height after D16 * ratio)`, placed at the bottom of the D16 box; the texture rows used are the lowest
      `cut(texture height * ratio)` rows. The origin is cut after adding the scroll. Skipped when the bottom of the quad is
      above the screen or its top is below row 4096.
    * `DrawTexturePercentageBottomUp(tex, ratio, x, y, w, h, ...)`: the same fill from the bottom but with the box size as given
      (no icon factor, no offsets) and no minimum ratio.
    * `DrawTexturePercentage(tex, ratio, x, y, w, h, ...)`: fills from the **left**: the drawn width is `cut(w * ratio)`, the
      texture columns used are the leftmost `texture width * ratio` (not cut). No minimum.
    All three: flag V; nil texture draws nothing. Source: class E (source only).
D18. **Item icon** (`DrawItemIcon(item, x, y, alpha, w, h)`): nothing if the item is nil or has no icon texture. The icon is tinted
    with the item's own colour (red, green, blue of the item), except when the item has a colour-mask texture, in which case the
    icon is tinted white and the mask texture is drawn on top (D17 mask form with ratio 1) in the item's colour. If the item
    holds a fluid container (or its world item does) **and** has a fluid-mask texture, the icon is drawn with the D16 icon form,
    then the fluid mask is drawn with the D17 mask form, ratio = amount divided by capacity, in the fluid's colour. Otherwise the
    icon is drawn with `DrawTextureScaledAspect` (D15). `DrawScriptItemIcon(scriptItem, ...)`: the script item's normal icon
    through D15 with the script item's colour. Source: class E (source only); probe B_item_icons.
D19. **Sub-rectangle draw** (`DrawSubTextureRGBA(tex, subX, subY, subW, subH, x, y, w, h, r, g, b, a)`): nothing when tex is nil,
    the element is hidden, or any of subW, subH, w, h is 0 or less. The sub-rectangle is in pixels of the texture's **trimmed
    image** (origin at its top-left), clamped into the image; it maps to the matching part of the texture's region on its page.
    The destination is placed at `x + absolute x + own x scroll + texture offset x` (and y) **without any cut** (fractions
    stay), at the size `w` by `h` as given (no cut). Skipped when the bottom (`y + h`) is above the screen or `y` is below row
    4096. A fractional destination is sampled at pixel centres (D33), so a destination x of 10.5 yields coverage different from
    10 or 11: probe B_draw_primitives. Source: class E (source only).
D20. **Tiled draws** (`DrawTextureTiled`, `DrawTextureTiledX`, `DrawTextureTiledY`, `DrawTextureTiledYOffset`): nothing if the (quirk Q201)
    texture is nil, the element hidden, or w or h is 0 or less. They repeat the texture at **its trimmed size** from the given
    origin to fill the w by h box, and cut the last repeat (the sub-rectangle starts at the texture's top-left and has the
    remaining width or height) so nothing leaves the box; each repeat is a D19 draw at float positions (so texture offsets are
    added to every repeat). `Tiled` fills both axes (rows first), `TiledX` one row, `TiledY` one column (the repeat is the
    texture's width and the box position x is fixed), `TiledYOffset` draws, for each row, the piece of the texture between its columns 0 and `w` (clamped to the texture's width) **stretched to the
    full width `w`** (the texture is not repeated horizontally: the picture is one stretched axe per row), starting the first row inside the texture at
    row `y mod texture height` (the pattern is anchored to the screen y). Source: class E (source only); probe B_draw_primitives.
D21. **Flipped and cut-out draws.** `DrawTexture_FlippedX(tex, x, y, w, h, colour)` mirrors the picture left-right (the left and
    right texture coordinates swap) at `x + absolute + scroll` (not cut, **no** texture offset), size w by h as given.
    `DrawTexture_FlippedXIgnoreOffset` is the same. `DrawTextureIgnoreOffset(tex, x, y, w, h, colour)` draws without offset at
    the cut origin and the given size (the sizes are integers here). `DrawUVSliceTexture(tex, x, y, w, h, colour, u0, v0, u1, v1)`
    draws the part of the texture between the fractions u0..u1 and v0..v1 (0 to 1 of the trimmed image) in a box of w by h
    whose part corresponding to the same fractions is drawn: the origin is moved by `u0 * w`, the far edge is pulled back by
    `(1 - u1) * w`, the texture coordinates are cut to three decimals; the scroll is added as a whole number. The texture offsets
    are added. Flag V; no skip. Source: class E (source only).

### Lines and polygons

D22. **Line** (`DrawLine(tex, x1, y1, x2, y2, thickness, r, g, b, a)`): the four end points are cut as in D2. The line is a
    quadrilateral, not a rectangle: with `t` the thickness number, for a line that runs down-right or up-left (x and y
    increase together, including axis-parallel lines) the corners are the end point 1 displaced by `(+t, -t)` and by `(-t, +t)`
    and the end point 2 displaced the same two ways; for a line that runs down-left or up-right they are displaced by `(-t, -t)`
    and `(+t, +t)`. So a horizontal line of thickness 1 is a thin parallelogram two pixels thick vertically at its centre line
    and sheared by one pixel at each end; thickness is a half-width in each of the two diagonal directions, not the line's
    width. A texture, if given, is stretched over the quad. Flag V. Rasterising: a pixel is covered when its centre is inside the quad, with the centre
    exactly on a left or top edge counted inside and exactly on a right or bottom edge counted outside; measured: the horizontal line (20,20)-(120,20)
    of thickness 1 covers rows 19 (columns 20 to 119) and 20 (columns 19 to 118), 100 pixels each; thickness 3 on (20,40)-(120,40) covers rows 37 to 42 with the left
    end moving 22, 21, 20, 19, 18, 17 and the right end 121 to 116 (a sheared band); a vertical line of thickness 1 covers 2 columns (139, 140 for x = 140); a thickness-1
    diagonal has a horizontal cross-section of 4 pixels (thickness 2: 8) centred on the line. Oracle run s1-probes-20261108T041734Z-fdcc77 (B_line_polygon). Source: class E (source only); probe B_line_polygon.
D23. **Polygon** (`DrawPolygon(tex, x1, y1, x2, y2, x3, y3, x4, y4, r, g, b, a)`): the four points are placed at
    `point + absolute position + own scroll` (floats, not cut, no visibility check, no skip) and joined in order. With a texture
    the whole texture region is mapped corner to corner in the order of the points; without one it is flat colour. Source:
    class E (source only); probe B_line_polygon.
D24. **Rotated texture** (`DrawTextureAngle(tex, centerX, centerY, angle, r, g, b, a)`): flag V. The texture is rotated about the
    point `(centerX, centerY)` plus the element's absolute position (**the element's own scroll is not added**). The half sizes
    are the trimmed width and height divided by 2 with **integer division** (a 31 pixel wide texture has half width 15), so an
    odd-sized texture gives a quad one pixel smaller than the texture in each direction: the corners are the centre plus or minus
    the half sizes, rotated. At angle 0 the picture is upright and unmirrored; a positive angle turns it **clockwise on the screen**; the
    angle is in degrees. The corners are floats, not cut. The texture offsets are ignored. Source: class E (source only);
    probe B_line_polygon.

### Text placement

(Glyph rules, widths and heights: [fonts-and-text](fonts-and-text.md).)

D25. **Left text** (`DrawText(font, text, x, y, r, g, b, a)`; the versions without a font use the Small font): nothing if the text
    is nil; nothing if `t + 100 < 0` or `t > 4096` where `t = cut(y + absolute y + own y scroll)` (a line is drawn if its top is up
    to 100 pixels above the screen). No visibility check. The origin of the text is `x + absolute x + own x scroll` and
    `y + absolute y + own y scroll`; the text routine cuts it to whole pixels (fonts-and-text F11). The colour and alpha apply to every glyph.
    The version with an extra number after y (`DrawText(font, text, x, y, zoom, r, g, b, a)`) draws at scale `zoom` (fonts-and-text F12) and has
    **no skip rule**. Source: class E (source only); probe B_text_draw.
D26. **Unclipped left text** (`DrawTextUntrimmed`): like D25 without the skip rule. Source: class E (source only).
D27. **Centred text** (`DrawTextCentre(font, text, x, y, ...)`): the string is measured (fonts-and-text F7) and the left end is placed at
    `x - measured width / 2`, using integer division of the measured width (the half of 31 is 15, so an odd width puts the string
    one half pixel to the right of the true centre).
    The position is then handled as D25 without the skip rule. Multi-line text: the measured width is that of the widest
    line and **all lines start at the same left end** (each line is left-aligned in the block; they are not individually
    centred). Source: class E (source only); probe B_text_draw.
D28. **Right text** (`DrawTextRight`): the left end is placed at `x - measured width` (the width of the widest line); all lines
    start at that left end (not right-aligned individually). No skip rule. Source: class E (source only); probe B_text_draw.
D29. **Text on a background** (`drawTextWithBackground(font, text, x, y, r, g, b, a, padX, padY, bgR, bgG, bgB, bgA)`): first a
    rectangle (D6) at `(x - padX, y - padY)` of size `(measured width + 2 * padX)` by `(font line height + 2 * padY)` in the
    background colour, then the text (D25). The height is one line height whatever the number of lines. Source: class E
    (source only); probe B_text_draw.

### Clipping (scrolling lists, panels, text boxes)

D30. **The only clip tool is the stencil.** There is no scissor rectangle for interface elements (the scissor is used only for the
    per-player viewport of the floating text frame, G3). Lua turns a clip on with `setStencilRect(x, y, w, h)` (rectangle,
    relative to the element, plus its absolute position, cut separately to whole pixels as D2 but without scroll) or
    `setStencilCircle(x, y, w, h)` (a stretched circle picture; every pixel of the box whose circle-picture alpha is above 0
    counts as inside), turns it off with `clearStencilRect()`, and can pause and resume it with `suspendStencil()` and
    `resumeStencil()` and repaint it with `repaintStencilRect(x, y, w, h)`.
    * Effect: while a clip is on, **every** draw (rectangles, textures, text, lines) puts a pixel on the screen only if that pixel
      lies inside the clip; this holds for the element's children and for any element drawn later in the frame until the clip is
      cleared.
    * **Nesting is intersection.** Setting a second rectangle while one is on restricts drawing to the part of the new rectangle
      that is also inside the previous one (the new rectangle writes its mark only where the earlier mark is). Clearing removes
      the innermost one and drawing returns to the outer region. Each clear that brings the depth to zero turns the test off
      and wipes the marks.
    * The depth counter is shared by the whole interface and is set to zero at the start of every interface frame, **but the clip itself is not
      cleared with it**. Every set must be paired with a clear in the same frame; an unpaired set leaves the clip on **in all later
      frames**: everything drawn afterwards, outside the leaked rectangle, is invisible (the panel's own background, every other element, the menu
      behind) until a balanced set and clear pair runs in a later frame (measured: a panel that sets (600,200,100,100) once and never clears it makes the
      whole 1280 by 720 frame black except its own red rectangle cut to 600..699 by 220..239, in every following frame; a later balanced pair restores
      drawing). A clear with the depth at zero does nothing, so the leak cannot be undone by an extra clear: only a set followed by its clear
      resets the state. Oracle run s5-probes-20261108T050658Z-7998f0 (probe B_stencil_scroll, whose unpaired part caused it; separate probe B_stencil_leak written).
    * Depth is stored in an 8-bit value per pixel; more than 255 nested clips would wrap (not reachable in the stock Lua).
    * `suspendStencil` turns the clip test off (and the alpha test: pixels of alpha 0 are then written too) without changing the
      depth; `resumeStencil` turns both on again. `repaintStencilRect` re-marks the given rectangle (inside the current depth) so
      the clip covers it after a child has changed the marks; it does nothing when the depth is zero.
    * The clip also applies to the pixels written by quads with alpha: the clip test does not depend on the draw's alpha.
    Source: class E (source only); probe B_stencil_clip.
D31. **Scrolled content.** The scroll offsets do not clip. A scrolling panel shows only a window because it set a stencil
    rectangle; its children are placed by D1 (parent scroll added to the child's absolute position) and draw outside the window
    unless the clip is on. `setMaxDrawHeight(h)` on an element makes a **child** of it with `y >= h` not be rendered at all (its
    render callbacks do not run) and makes the element ignore mouse input below `h`; it does not cut pixels. By default
    children are rendered even if they lie outside their parent's rectangle; `setRenderClippedChildren(false)` makes the
    engine skip a child whose rectangle (position plus height) lies entirely above the top or at/below the bottom of its
    parent's rectangle. Source: class E (source only); probes B_stencil_clip.
D32. **Alpha test.** Pixels written by a quad with a texture are dropped when their final alpha is 0 only where the alpha test is on
    (it is on in the interface frame; `suspendStencil` turns it off). With the test on and the compare mode "greater than 0"
    set at the frame start, a texel of alpha 0 never changes the screen or the clip marks. Source: class E (source only).

### Rasterising

D33. **Sampling.** A quad is rasterised the usual way: a pixel is covered when its centre lies inside the quad. A quad with whole
    pixel corners therefore covers exactly the pixels between them. A texture on a quad of the same size as the texture region
    is sampled 1:1 (each pixel takes one texel). For enlargement the stock filter of interface textures is "nearest" for pack
    textures of the interface packs (textures.md X9), for reduction "linear" (X9); loose files and fonts use linear in both directions.
    Source: class E (source only); probe B_scale_filter.
D34. **Order and overlap.** Quads are drawn in the order of the calls; later calls cover earlier ones; there is no depth test in the
    interface frame. Source: class E (source only).

### Widgets that exist in the engine

D35. **Nine-slice frame** (the engine frame widget used by the text entry box; also the draw method of a nine-patch texture asset for
    Lua): nine texture pieces drawn with the D12 stretch form and one colour (default colour 50, 50, 50 with alpha 212 of 255,
    that is a dark grey frame at about 83 percent opacity): the four corners at the piece sizes (the border widths given at
    creation), the four edges stretched along one axis, the centre stretched to fill. The corner pieces are drawn at the border
    widths (left width, top width, right width, bottom width), not at the texture sizes. The colour's alpha is the frame's alpha.
    The stock text box frame uses the pieces `media/ui/Box_*.png` with border widths of 5 pixels. Source: class E (source only);
    probe B_textbox.
D36. **Text entry box** (`UITextBox2`, used by the shipped text entry controls): see fonts-and-text F26 to F29.
D37. **Tooltip progress bar** (`DrawProgressBar(x, y, w, h, fraction, r, g, b, a)` on the item tooltip): the fraction is limited to
    0..1; let `done = floor(w * fraction)`; a background rectangle `(x - 1, y - 1)` of `(w + 2)` by `h` in grey 0.25 (alpha 1); if
    the fraction is neither 0 nor 1, a rectangle `(x + done, y)` of `(w - done)` by `(h - 2)` in grey 0.5; and the fill `(x, y)` of
    `done` by `(h - 2)` in the given colour. Nothing is drawn when the tooltip is in measuring mode. Source: class E (source only);
    probe B_draw_primitives (the tooltip is a real element; the same sequence as drawn through rectangles is checked instead).
D38. **3D model panel** (`UI3DModel`): a panel that draws a character model (or a model with an animation) into the rectangle of the
    element: the model is rendered in its own pass into the screen rectangle `(absolute x, window height - absolute y - height)`
    of size `(width, height)` (cut), with a perspective-free view: the view size is 25 minus the panel's zoom (22 minus the zoom in
    "isometric" mode), the model is lowered by 0.5 (0.45 in isometric mode) unless the panel set its own y offset, it can be
    shifted with x/y offsets, and it is turned by the panel's direction or the rendered angle of its animation. The model is
    drawn after the panel's children and has depth testing in its own pass; the model's pass is not clipped by the interface
    clip (D30). Random "ext" animations play every 5 to 10 seconds when the panel enables them. All numbers here are
    **source only**; the picture is statistical (a character in a panel). Source: class E (source only); probe B_ui3dmodel.

### Traversal and visibility

D39. **Render order inside an element.** An element that is enabled and visible runs, in this order: its `prerender` callback, then
    the render of each of its children in list order (first in the list is drawn first, so is behind), then its own `render`
    callback. An element that is not enabled is neither updated nor rendered, and neither are its children. A child is skipped
    when its parent has a max draw height that is not -1 and not greater than the child's y. Source: class E (source only);
    probe B_render_order.
D40. **Hidden elements.** A hidden element's callbacks and its children's do not run. The visible flag of a child is not
    consulted through ancestors by the draw methods (D4), but a hidden parent never runs its children's render. Source:
    class E (source only).
D41. **Root list order.** The roots of the interface are rendered in list order, first to last (the last is on top). Elements the
    Lua marks "always on top" are moved to the end of the list each update; elements raised with "bring to top" are moved to the
    end; elements marked "back most" are moved to the beginning; the tooltip object is kept at the end; elements that follow the
    game world are rendered in the floating text frame instead (render-stage G3). Source: class E (source only);
    probe B_render_order.
D42. **Debug outline.** In debug builds with a debug option on, each element outlines itself with four 0.5-alpha cyan rectangles;
    not present in the release. Not specified.

## Quirks

Q-line (the thickness of a line is a diagonal displacement, D22); Q-aspect (a trimmed texture is centred as its trimmed image but
scaled by the factor of the original frame, D15); Q-centre (multi-line centred and right text keep all lines left-aligned, D27 and
D28); Q-quantise (truncated bytes, D8). These are copied behaviours, not defects to fix; registry rows will be added by the owner's
merge of this fragment (`docs/parity/fixes.md`), ids not assigned here.

## Ranges and edge cases

* Huge or non-finite coordinates: cut to a 32-bit integer by the language rules (a NaN becomes 0, values beyond the range clamp to the
  limit of the integer); not measured.
* A fractional element position (x = 10.7) is cut at every level of the parent chain (D1), so child draws land on whole pixels
  unless a float method (D19, D20, D23, D24) is used.
* Text is drawn even when the element is partly or wholly off screen to the left/right/bottom (no skip), only the top/bottom
  skip rules apply (D5, D25).
* Many draws per frame are fine: the draw list grows; there is a fixed buffer for 5,000 state changes per frame that flushes
  and starts again (no visible effect).

## Randomness

None (the model panel's random ext animation is statistical, D38).

## Lua-visible API

On every UI element object (`UIElement`, and the classes derived from it that Lua can see: `UI3DModel`, `UITextBox2`,
`ObjectTooltip`, `RadialMenu`, `ActionProgressBar`, ...): `DrawTexture`, `DrawTextureColor`, `DrawTextureCol`, `DrawTextureScaled`,
`DrawTextureScaledCol`, `DrawTextureScaledColor`, `DrawTextureScaledUniform`, `DrawTextureScaledAspect`, `DrawTextureScaledAspect2`,
`DrawTextureScaledAspect3`, `DrawTextureIcon`, `DrawTextureIconMask`, `DrawTexturePercentage`, `DrawTexturePercentageBottomUp`,
`DrawSubTextureRGBA`, `DrawTextureTiled`, `DrawTextureTiledX`, `DrawTextureTiledY`, `DrawTextureTiledYOffset`,
`DrawTextureIgnoreOffset`, `DrawTexture_FlippedX`, `DrawTexture_FlippedXIgnoreOffset`, `DrawUVSliceTexture`, `DrawTextureAngle`,
`DrawLine`, `DrawPolygon`, `DrawItemIcon`, `DrawScriptItemIcon`, `DrawText`, `DrawTextUntrimmed`, `DrawTextCentre`, `DrawTextRight`,
`drawTextWithBackground`, `StartOutline`, `EndOutline`, `setStencilRect`, `setStencilCircle`, `clearStencilRect`,
`repaintStencilRect`, `suspendStencil`, `resumeStencil`, `getAbsoluteX`, `getAbsoluteY`, `getXScroll`, `setXScroll`, `getYScroll`,
`setYScroll`, `setScrollChildren`, `setScrollWithParent`, `setMaxDrawHeight`, `clearMaxDrawHeight`, `setRenderClippedChildren`,
`setAlwaysOnTop`, `backMost`, `bringToTop`, `isVisible`, `setVisible`, `isEnabled`, `setEnabled`; `UIManager.DrawTexture`; the
renderer returned by `getRenderer()`: `render`, `renderi`, `renderRect`, `renderline`, `renderlinef`, `renderPoly`, `renderflipped`,
`renderClamped`, `glStencilFunc`, `glStencilOp`, `glColorMask`, `glBlendFunc` and the other `gl*` calls (they put raw state changes
into the frame list; not specified beyond "they apply in call order"). Names only; the argument orders are as in the surface list.

## Harness

`ui_draw` (none yet). Probes (stock client, `-- context: menu`): `B_draw_primitives.lua`, `B_alpha_blend.lua`, `B_stencil_clip.lua`,
`B_line_polygon.lua`, `B_text_draw.lua`, `B_scale_filter.lua`, `B_render_order.lua`, `B_item_icons.lua`, `B_textbox.lua`,
`B_ui3dmodel.lua`. Each creates a panel whose render callback draws the primitives at known positions on a flat background and
calls `P.shot`. The harness compares our engine's frame with the stock frame pixel for pixel in the primitive area (expected
exact except for the final-pass difference, see render-stage G7).

## Examined / not examined

Examined (class E read): all draw methods of the UI element; the quad builder (position, colour, texture coordinates, line
geometry, polygon); the blend styles; the stencil calls; the render traversal; the nine-slice frame; the 3D model panel's draw call;
the tooltip bar. Not examined: the texture-combiner (colour-modified textures), the outline shader behind
`StartOutline`/`EndOutline` (shader parameters only), the radial menu and the vehicle gauge widgets (draw with the same
methods), the minimap/world-map widgets (own shaders), the `AtomUI*` family (a newer 2D scene API with SDF text), the tutorial
and debug-console widgets, and every `ISUI*` Lua widget (they are Lua, not engine). Every number above not listed under "Oracle confirmation" is still source only.

## Oracle confirmation

Run `s1-probes-20261108T041734Z-fdcc77` (1280 by 720 window, menu context), checker `tests/oracle/ui/check_B.py` (output kept in `.local/ui-work/check_B_run1.txt`).

Confirmed with measured numbers: D1 (a child at 10.9, 400.9 starts at 10, 400; a grandchild at 10.9, 10.9 inside it at 20, 410); D2 (rectangles at 40.5 and 70.9 with sizes 20 and 20.9 cover
exactly 20 by 10 pixels from the cut origin; x = -10.6 with w = 30 covers 0 to 19); D3 (an opaque red rectangle over a half-alpha white one stays (255,0,0); the white is 191); D6 (rectangle
bounds, zero width draws nothing, negative sizes mirror); D7 (alpha 0 changes no pixel); D8 (colour bytes are truncated: the background 0.5 is 127; channel values 0, 0.1, 0.2, 0.25, 0.3, 0.5, 0.7, 0.9,
0.999, 1, 1.5, -0.5 give 0, 25, 51, 63, 76, 127, 178, 229, 254, 255, 255, 0); D9 (white over 127 at alpha 0.1 to 1.0 gives 140, 153, 165, 178, 191, 204, 216, 229, 242, 254, 255, which is the
over formula with the byte alpha, within 1; black over 127 gives 115 down to 0); D11 (plain draw at (10,110) occupies columns 11 to 41, rows 111 to 141: offset (1,1) added, trimmed size
31 by 31); D12 (scaled draws fill the box from its origin, without offsets); D14 (scale 1.5 gives origin 231, size 46); D15 (Aspect in a 64 by 64 box: 62 by 62 at (21,21), pixel-equal to the
2 times nearest enlargement; in a 128 by 32 box 31 by 31 at (168,20); Aspect2 fills 64 by 64; Aspect3 equals Aspect for a square frame); D16 (Icon in a 64 by 64 box: 62 by 62 at (422,22)); D20 (Tiled at pitch 31
with cut last repeats, pixel-equal; TiledYOffset stretched, see above); D21 (FlippedX at (340,110): pixel-equal to the mirrored sprite, no offset); D22 (see above); D23 (polygon covers the
pixel-centre rasterisation of its four points, overlap 0.998, colour (255,127,127)); D24 (angles 0, 90, 180, 270 about the given centre match the sprite turned clockwise by that angle; quad 30 by 30
for a 31 by 31 texture); D25 to D29 (left text starts at x plus the first glyph's x-offset; centred text starts at x - width/2 using the measured width; right text at x - width; all lines of
multi-line centred and right text start at the same column; text with background draws a box of (width + 12) by (line height + 8) at (x - 6, y - 4); alpha 0.0 text draws nothing; alpha 0.5 text peaks at 172);
D30 (single clip, nested clips = intersection, clear restores the outer clip, a circle clip covers a disc of 5,286 pixels for radius 40 (5,027 expected), fractional clip rectangle cut to whole
pixels, suspend/resume, a clip applies to half-alpha draws); D39 (prerender under children under own render; later children over earlier); D41 (root list order, always-on-top above, back-most behind the first
root, bringToTop moves a root last).

Corrected by the run: D6 (negative size was "not known"); D20 (TiledYOffset stretches, it does not repeat horizontally).

Not observed in this run, so still source only: D4 (visibility check of draw methods called on hidden elements); D5 (the skip rules only affect quads that are off the screen anyway: not decidable by a
picture); D10 (not-ready texture); D13 (the four-corner draw ignores the element's position: the panel was at the origin, probe `B_draw_offset.lua` written); D17 and D18 (mask, percentage, item and
fluid icons: no fixture); D19 (the sprite region used had no opaque pixels: probe changed to region (14,0,16,14)); D26 (untrimmed text: no difference visible); D31 (scroll children, max draw
height, render clipped children: probe `B_stencil_scroll.lua` written); D35 to D37 (nine-slice and tooltip bar: the text box frame was seen, not measured); D38 (the 3D model panel draws nothing in the menu
context: the shot is the flat background; needs a world context with a character); D40, D42; the unpaired-clip reset of D30. Reasons are in the list of probes to rerun.

## Cross-check with the call traces of real screens (round 3)

Source: `.local/ui/s3-census-20261108T043843Z-ed5c15/mod_output.jsonl` (six single-frame call traces of the shipped interface: menu, HUD, inventory, tooltip, crafting, context menu; every call to an engine name with its arguments), and `s4-census-*`.

* **D39 (order inside an element) confirmed on real screens.** The callback sequence of the HUD trace is `ISInventoryPage:prerender`, then for each of its three buttons `ISButton:prerender`, `ISButton:render`, then `ISInventoryPage:render`; the same pattern repeats for the second player's page, then the next root (`ISButtonPrompt`), and for windows: `ISCharacterInfoWindow:prerender`, `ISCollapsableWindow:prerender`, buttons, the tab panel and its content, then the window's own `render`. The own render comes after all the children's.
* **D30 (clip) used the way the rules assume.** In the five traces that were not cut off by the trace limit every `setStencilRect` is paired with a `clearStencilRect` (depth 0 at the end); the deepest nesting is 1 in the HUD, inventory, tooltip and context menu, 2 in the crafting frame (the clip of a scrolling list inside a window clip); the first call in each case is `setStencilRect(0, 0, w, h)` in the element's own coordinates (for example `0, 0, 428, 17` for the inventory title bar).
* **D7 matters in practice.** Of 3,421 `DrawTextureScaledColor` calls in the six frames, 525 (15 percent) have alpha exactly 0 (for example the invisible highlight frame `0, 0, 15, 15` colour 0 0 0 alpha 0 and the 0.7 grey border strips with alpha 0 of a hidden button state); they are dropped.
* **D2 matters in practice.** 303 of those calls (9 percent) have a fractional position or size (for example width 385.184211, x 33.333333: scaled layouts): the cut rule decides every one of them. None has a negative size, so D6's mirroring is not exercised by the stock interface.
* **D25 matters in practice.** `DrawText` and `DrawTextRight` are called with fractional y (0.5, 3.4) in the crafting frame: the origin is cut before drawing.
* **Draw mix of one frame** (HUD): 250 filled rectangles, 24 `DrawText`, 20 `DrawTextureScaledAspect` (15 by 15 icons with tint 1 1 1 1), 20 `DrawTextureColor`, 12 `DrawTextRight`; crafting: 747 rectangles, 107 texts, 80 aspect icons, 42 coloured textures. Nothing here contradicts D6 to D29.

## Oracle confirmation, second run

Run `s4-probes-20261108T044532Z-b38ed1` (all B probes again, fixed and new ones), checker `tests/oracle/ui/check_B.py`, output `.local/ui-work/check_B_run2.txt`.

Newly confirmed: D13 (the four-corner draw with corners (20,20) to (84,84) in an element at (300,200) is drawn at screen (22..75, 24..79): the element position is **not** added); D23 (the polygon with points (120,20) to (184,84) in the same element is drawn at (422..475, 224..279): the absolute position (300,200) **is** added); D24 (the rotated texture about (250,50) is centred at screen (548, 249.5): the absolute position is added); D19
(`DrawSubTexture` of the region (14,0,16,14) stretched to 32 by 28 at (380,110) is pixel-equal to the 2 times nearest enlargement of that sprite region, with the texture offset (1,1) added; a destination at (420.5,110.5) with size 16 by 14 shows the piece pixel-exact with its left/top pixel at (421,111): a half-pixel destination is placed on whole pixels, no blur).

Still source only: D31 (probe `B_stencil_scroll` raised a Lua error calling a missing wrapper method: now calls the engine methods through the element's engine object; rerun), the scroll part of D13/D23 (the Lua wrapper's `setYScroll` is clamped by the scroll height: the probe now calls the engine method).

## Oracle confirmation, series 5 (round 4)

Run `s5-probes-20261108T050658Z-7998f0` (all B probes again), checker `tests/oracle/ui/check_B.py`, output `.local/ui-work/check_B_s5-probes.txt`.

**Contradicted and corrected:** D30 (an unpaired clip does not reset with the frame: see the corrected bullet of D30; the earlier text said the next frame starts clean).

Newly confirmed: D13, D23, D24 with scroll: with the element scrolled by (-40,-30) the polygon, the plain texture draw and a rectangle move by exactly (-40,-30) (pixel-equal after the shift), while the rotated texture (D24) and the four-corner draw (D13) do not move at all (they ignore the scroll; the rotated one adds the element position, the four-corner one neither).

Still source only: D31 (max draw height, render clipped children, scrolling parents: the probe's frame was hidden by the leaked clip; the probe is split, `B_stencil_scroll` rerun), the effect of D30's depth reset when the stencil of a hidden element is leaked by a hidden child.

## Oracle confirmation, series 6 (round 5)

Run `s6b-probes-20261108T051941Z-7a34bc` (probe B_stencil_leak, clip set once in the first frame and never cleared): the frame of the set itself is drawn (921,600 lit pixels); in the **following frames the whole frame is black (0 lit pixels), including a rectangle drawn after the leak inside the leaked rectangle's area without a new set**: nothing at all is drawn until a clip is set again (the earlier run, which set the clip every other frame, showed only the new clip's rectangle). A later balanced `setStencilRect`/`clearStencilRect` pair restores drawing (913,528 lit pixels). So the leak is "the test stays on with a stale reference value while the marks are cleared every frame": D30's corrected bullet stands, with this sharper description.

Run `s6-probes-20261108T051831Z-a65a3e`: `B_stencil_scroll` drew no child panel (they were added to a panel that had not yet been instantiated, so they were not attached to the engine element); fixed (instantiate first), D31 and the scrolling-parent part of D1 stay source only until the next run.

## Oracle confirmation, series 7 (round 6)

Run `s7-probes-20261108T052355Z-371aac` (B_stencil_scroll alone, children added after the panel was instantiated), checker `tests/oracle/ui/check_B.py`. **D31 confirmed**: with `setMaxDrawHeight(50)` on a 100 by 60 parent at (20,20), the children at y 0 and 30 are drawn (at (25,20) and (50,50), 20 by 20) and the child at y 70 (beyond the parent, y not below 50) is not drawn; with the default render-clipped-children setting (on) a child wholly below its parent (205,90), one wholly above it (visible part (240,0)-(259,9): it extends off the top of the screen) and one sticking out to the right ((270,60)-(329,79), 60 wide, parent edge at 300) are all drawn in full; after `setRenderClippedChildren(false)` the children wholly below and above are not drawn and the one partly inside is still drawn in full ((470,60)-(529,79), not cut at the parent's right edge 500).

Still source only: the scrolling-parent shift of D1 (child of a parent with scroll children on: the Lua wrapper's `setYScroll` is clamped by the scroll height of 0, so the child stayed at parent + 10; the probe now sets the engine scroll directly: rerun `B_stencil_scroll`).

## Final counts (after series 7)

Ledger rows of this spec (`.local/ui-work/ledger-B.tsv`): 46 rows, 31 verified by the oracle (`tests/oracle/ui/check_B.py`), 7 partly observed, 8 still source only; the source-only rules are those listed as "Not observed" above (missing fixture, probe to rerun, or a quantity no picture shows).
