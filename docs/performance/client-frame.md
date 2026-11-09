# The client's frame: where the time went and the shape that fixes it

Role: implementer (performance), Track C. Written 2026-11-05 before the code of the same day; the measured rows are in
[running-the-client](../dev/running-the-client.md) and the roadmap log. Targets (owner, 2026-11-05): release, 1920x1080, built-up area: a
steady pan or zoom frame no slower than the stock game's frame (about 1 ms without lighting), idle frames free, first picture under
1 s after the packs are loaded, a debug build playable (20 frames a second).

## What was measured (before)

Release, RTX 5080, machine load average 14 to 22, `r_ero_c` at 1920x1080 (1,650 sprites in view), case "pan with `d` held":

| Step of one new picture | ms (mean) | Cause |
|---|---|---|
| cut-away plan | 9 | the square map of the whole window area and the field-of-view lookups, rebuilt for every camera step |
| gather squares | 6 | the sprite list of every square in the window, rebuilt every step |
| load sprites | 23 (first picture 700) | every new sprite decoded its whole PNG page again; the page was thrown away |
| atlas and draws | 5.6 | a new 4096 x 2048 atlas packed and painted on the CPU for every picture, then uploaded |
| record and submit | 3.1 | the atlas upload and two draws per sprite |
| GPU (world pass and final pass) | 0.5 to 0.8 | not the problem |
| present | 27 on Xvfb only | the X server copies the 8 MB picture; not paid on a real display |

Also: an idle window drew and presented in a loop with one thread at 100 % (the loop never waited for events), and a debug build
(no optimisation anywhere, not even the PNG decoder) took 10 s for the first picture and 0.25 to 0.8 s per pan step: that is the
"2 fps" and the "very long launch" the owner saw.

## The shape

1. **A picture is a scrolled window onto a larger cached world picture (the canvas).** The world pass draws every sprite on whole
   pixels of the zoom-1 world picture, and the camera offsets are whole numbers, so moving the camera by whole pixels moves the
   picture without changing a pixel. The canvas is the world picture of a rectangle larger than the window (a margin of half a
   window on every side, within the GPU's size limit); a pan frame copies the window's part of the canvas into the picture the final
   pass reads (a texture copy), runs the final pass (colour curve, zoom filter) and the blit. No sprite is touched: a handful of
   draws, no CPU work proportional to the scene.
2. **Exactness is checked, not assumed.** Everything that depends on the player (the cut-away plan, the see-through fade near the
   player, the field of view that darkens squares) is a property of the placed sprites. A worker thread builds the exact placed-sprite
   list for the newest camera (what the old per-frame path computed, without the atlas and the GPU) and compares it with the list
   the canvas holds for that window (same sprites, same places, same light, fade and cut, in the same order). Equal: the canvas shows
   exactly the exact picture. Different: the worker builds a new canvas centred on the camera. A canvas is therefore never trusted
   for a camera nobody has verified; between a change of the plan and the new canvas (one worker cycle, tens of milliseconds) the
   old canvas stays on the screen. When the camera stops, the picture on the screen is the verified one; the window harness and
   `--capture` wait for it. If a canvas built with a larger plan area disagrees with the exact list at its own centre (edge effects
   of the plan), the worker falls back to a canvas with no margin, which is the exact frame itself.
3. **The scene thread owns the world and the CPU half.** World loading, sprite packs, the cut-away plan, frame building, the atlas
   and the canvas drawing all run off the main thread (wgpu's device and queue are thread safe, so the worker records and submits
   its own passes). The main thread reads events, composes the picture from the newest canvas and presents, so a slow build or a
   pack load never stops the window. The window opens first and shows a plain loading picture until the first canvas is ready.
4. **One atlas for the whole run.** Sprites get a place in a persistent 4096 x 4096 atlas the first time they are drawn and are
   uploaded once (a full atlas starts over); a frame carries only the new sprites. A canvas whose sprites do not fit even an empty atlas (a 2560x1440 window at zoom 2.5 in a forest) is drawn in runs, each run reading its own atlas inside the one world pass (2026-11-08, `atlas_split.rs`, roadmap log); the picture is the same. Pages of the sprite packs are decoded once, in
   parallel, with every sprite cut out.
5. **Draw calls.** The world pass keeps the stock's per-sprite stencil reference (one draw per sprite and rule), because the
   tile-membership test is what gives the same pixels; it now runs only when a canvas is built, on the worker. Batching it
   further needs a per-sprite tile id the stencil cannot take; it is left until a measurement says the canvas builds are too slow.

## Pixel equality

The offscreen path (`vanilla_offscreen`, the world gate) keeps one frame per shot with its own atlas and is not touched by the canvas;
its pictures must stay equal, which the world gate proves. The window path is compared with it by `client_window` (the picture the
window presents equals the offscreen picture of the camera the client reports, pixel for pixel), and a probe compares scrolled canvas
pictures with exact ones over many camera steps. The depth reference of a frame (its smallest tile key) differs between a canvas and
an exact frame; ties are decided by quantised depth differences far larger than that, and the probe counts differing pixels.

## Debug builds

`[profile.dev.package."*"]` builds dependencies at optimisation level 3 and the hot workspace crates at level 1
(`Cargo.toml`); the numbers are in the roadmap log.

## Result (2026-11-05)

Measured and tabulated in [running-the-client](../dev/running-the-client.md) ("Measured"): idle window 0 % of a core (was 100 %); a new
picture of a moving camera 0.14 to 0.26 ms of CPU and 0.38 ms of GPU at 1920x1080 in a built-up scene (was 49 ms of CPU); first picture
1.1 s from the start of the process (was 2.4 s; the window is up after 0.1 s); debug build 1.9 s to the first picture (was about 15 s) and
a picture every 1.4 ms of main-thread work. A canvas costs the scene thread 70 ms and is drawn whenever the sprites that reach the window
change, which in a built-up area is every few camera steps (the cut of the walls near the camera follows the camera's place in its
square). Pixels: world gate 342 shots identical (before and after), `client_window`, `render_scene`, `render_projection`, `vision` pass,
`canvas_probe` 0 differing pixels in 40 steps, debug and release present the same hash.

## What the exact check found, and what is left

- The tie rules of the stock-faithful picture depend on the northmost row of the sprites drawn (`tie_bias_levels`): in a frame taller than
  25 rows a ground-level roof-edge sprite far from the north gets the other sign of bias than a smaller frame gives it. By analysis a canvas
  is therefore drawn with the northmost row of the exact picture of its centre, and the check compares the class of every sprite's tie
  biases (against 0 and against one half) under the canvas's and the exact picture's references
  ([`PictureMap::same_in_window`]). The probe found no pixel it changed (0 of 50 steps at 1920x1080 differ), so the check is the guard, not
  a measured fix.
- The first canvases differed from the exact picture in 5,800 to 7,700 pixels: a bug of this work, found by the probe. Loading the sprites of
  a page cut every sprite out of the decoded page once, and a sprite named twice in one request had its image replaced by "missing" the
  second time; a larger canvas names more sprites twice, and the two pictures lost different walls. Fixed in `SpriteLibrary::load`.
- Update (2026-11-05, later): the stale cut is gone. The main thread shows a picture only for a camera the scene thread has answered, so every
  presented frame is exact (`moving_exact.py`: 221 pictures at two sizes and two speeds, 0 inexact). The price is cadence: one answer needs
  the check of the exact sprite list (16 to 18 ms) and, when the cut of walls changed, a whole canvas (70 ms), so a moving camera shows a new picture
  every 27 to 30 ms (median) and every 90 to 110 ms at the 90th percentile. Redrawing only the changed rectangle of the canvas (a second pass
  with a scissor over the sprites that meet it, a depth and stencil buffer kept per canvas, snapshots copied for the main thread, a merged
  sprite list with a draw-order key) would turn the 70 ms into about the check time; designed, not built.
- The cut-away plan (15 ms on the 3840x2160 canvas) and the squares (10 ms) are rebuilt for every canvas and for every check (9 and 6 ms); a
  plan that keeps the squares between pictures, and sprite lists kept per square, would take both down. Not done.
- The world pass still draws two calls per sprite with the stencil reference of its tile; at 1,700 to 3,300 sprites per canvas that is 14 ms of
  recording, on the scene thread. Batching needs a per-sprite tile id the stencil test cannot read; not attempted.
- The wait for the first picture is the load of the world (0.65 s: map files, tile tables, erosion setup), which the scene thread now does
  while the window and the GPU open.

## The stock client's frame, for comparison (2026-11-05)

From the recorded oracle run `.local/rates/client-20261104T033757Z-3c7bbf` (not committed; load average 19, 1280x720, the stock client in the GPU route,
silenced, idle at the default start with no zombies, lighting on): uncapped without vertical sync 1,859 to 1,921 frames a second, a frame of 0.52 to 0.54 ms (95th percentile
1 ms); with the game's frame cap 60. A new run with a moving camera and with lighting off was not made. Ours, same size class: the picture of a camera
that the canvas already holds costs 0.14 to 0.26 ms of CPU and 0.3 to 0.6 ms until the GPU is idle (0.01 ms of it is the final pass, by timestamp
query); a picture of a new exact camera needs the scene thread's 16 to 18 ms check.

## Cadence of new exact pictures, and why it stops where it does (2026-11-05, third pass)

Interval between two new exact pictures while a pan key is held (`r_ero_c`, release, private Xvfb, load average 14 to 16, 3 s of `d` then 3 s of `s`;
debug build one row): after the fast hash and the kept square contents (check 17.9 to 16.7 ms).

| Window | Pan speed | Median | 90th percentile | 95th percentile |
|---|---|---|---|---|
| 1280x720 | 600 px/s | 15.4 ms | 29.6 ms | 62.8 ms |
| 1280x720 | 1200 px/s | 16.0 ms | 50.0 ms | 63.9 ms |
| 1920x1080 | 600 px/s | 26.3 ms | 87.3 ms | 126.2 ms |
| 1920x1080 | 1200 px/s | 26.7 ms | 93.2 ms | 101.6 ms |
| 1280x720 debug | 600 px/s | 42.5 ms | 245.6 ms | 285.2 ms |

Pictures stay exact (`moving_exact.py`: 203 compared, 0 inexact; `canvas_probe` 0 of 40). The target of about 1 to 2 ms per new exact picture is **not met**.

**Why this architecture has a floor of about the check time (16 to 18 ms at 1080p), and what is needed to go below it.** The exact sprite list of a camera is a
function of the world and of the player's exact place and facing (the camera is the player). It is worked out from scratch for every camera:
cut-away plan 9 to 15 ms (the square map of the window area, the cut rules, and the sight model of `pz-vision` asked for `could_see` and `can_see` of
every square from the exact position), squares 6 to 10 ms (now 3 ms for squares seen before: contents are kept per chunk revision), placing 1.4 ms. The player's
place enters through: the sight model (line of sight and the view cone from the exact position and the facing), `has_in_front` for the squares of the player's
rooms (`interior.rs`), the two halves of the player's square (`collapsed.rs`), a band starting a fixed distance before the player (`fences.rs`), a dot product
for the fade of objects in front of him (`cutaway_look.rs`), and the box above his feet for the see-through fade (`build.rs`, `covers_the_player`). A sound
incremental scheme records each of those predicates with the squares it was asked about, and answers a new camera by replaying the recorded guards (a
few thousand comparisons, well under a millisecond) and recomputing only when one flips or the player's square changes (every 6 to 13 pan frames at 600 px/s,
so the plan would still be recomputed at that rate, and only the squares near the player and the squares newly in view would be worked out again). That needs
the sight model to expose its guards, and `pz-vision` is not in the crates this work may edit; it also needs a differential test of the replay against the
full recompute along thousands of random camera paths, which is the proof the invalidation rule has to carry. Not built. What was built toward it:
the contents of squares are kept per chunk revision (`SquareFactsCache::contents_of`), the maps use a fast hash (`fast_hash.rs`), the check is the only
per-camera cost left on the scene thread, and a canvas that holds the picture is shown at 0.14 to 0.26 ms of CPU.

Also not built (each needs the incremental list above to pay off): per-chunk cached draw ranges in a persistent GPU buffer (the canvas redraw, 70 ms,
only happens when the cut changes; with the changed-rectangle redraw it would cost about the check), batching of the per-sprite stencil draws (14 ms to record a
canvas; the stencil reference is per draw, so batching needs the tile id as a vertex attribute compared in the shader, with a second render target for the owner of
each pixel, and an equality proof against the 342-shot world gate), and parallel per-chunk work (the plan and the square list are built from one map by one thread;
splitting them by level or chunk band is possible after the squares are kept).

## Partition instead of guard replay: what the code allows (2026-11-05, fourth pass; analysis; steps 1 to 3 built in the fifth pass, see the last section)

Read from `render-shared/src/world/cutaway/*`, `cutaway_map.rs`, `player_sight.rs` and `vision/src/field.rs`. The player-dependent reach of each rule:

| Rule | Reach from the player | Depends on the exact place through |
|---|---|---|
| points of interest (`fences.rs`) | the band from 4 squares before him to 6 after, 10 wide, at most 14 squares | the floor of his place minus 4, the band's `|dy - dx| < 4.5`, `could_see` of each band square |
| fence runs (`fences.rs`) | a point of interest 1 to 6 squares before a run (3 for the other points) cuts the whole run | `can_see` of the point; the run itself (any length, truncated by the area) |
| player's rooms (`interior.rs`) | squares within 1.5 of him; the rooms found, then every run that occludes one of them | `has_in_front` of each square (dot with the facing), `can_see` |
| collapsed buildings (`collapsed.rs`) | buildings on the screen lines of each point of interest: 4 diagonal steps, a 3-square side set, 3 squares per level up to level 2 (about 7 squares) | which half of the point's square he stands in (left list first, right list only when the left is empty) |
| fade of objects in front (`cutaway_look.rs`) | the squares of his room and building | a dot product with his exact place |
| see-through fade (`build.rs`, `covers_the_player`) | his square and the 3 diagonal steps south-east | the box 128 by 256 pixels above his feet |
| light (`sees_square`, lighting on only) | the view cone and circle | exact place and facing |
| `could_see` / `can_see` (`pz-vision`) | none: `could_see_field` runs a line from every square of the area to the viewer, however far | exact place, facing, the cone |

So a radius exists for the *selection* (about 16 squares: 10 of band plus 6 of fence reach; 7 for collapsed), but not for the *result*: the walls and fences are cut by whole runs and
whole buildings, and the runs, the buildings and the rooms are read from a map that stops at the window's area (grown by 8 squares), so a run's length and its
`belongs_to_no_building` test change with the window; the exact picture is defined with that truncation (the offscreen path and the world gate), and a partition
that keeps the map per chunk must reproduce it by taking the runs of the window's own area.

What the partition would be, in the order that pays most (none of it is built yet):

1. **Lazy sight.** The rules ask `could_see` and `can_see` of a few hundred squares near the player (band, rooms, squares behind his room's walls), but the field is filled for every
   square of the area (14 % of the scene thread: `SightBlock::read` of the whole area, a line per square). A field that answers on demand, with the lines of the squares asked,
   gives the same answers by construction; the server keeps the eager field (its results stay byte-identical). Tested against the eager field on random viewers.
2. **A square map kept per chunk revision** (facts of the squares, which the cache already holds) with the per-picture part only: the sight answers and the area's edge. Today every picture
   inserts 15,000 facts into a new hash map.
3. **Neutral sprite lists per square.** `look_of` changes a square's sprites only for squares with a cut flag, inside a collapsed building's rectangle, in the player's room or
   within the see-through fade; every other square draws its neutral list, which can be kept per chunk revision and reused.
4. Only then the chunk draw ranges, the changed-rectangle redraw and the stencil batching have a CPU side that is fast enough to matter.

Estimated: the check falls from 16.7 ms to about 6 ms with 1 to 3 (plan 2 to 3 ms, squares 2, place 1.4); reaching 1 to 2 ms needs 4 and a placement that is also incremental. A
differential test (full recompute against the partitioned one at every step of thousands of random camera paths, in two built-up scenes) is the proof each step needs; the
three steps above are written so that each can be checked alone against the present code. About the anchor: in this client the camera is the player, so each camera step is an
anchor step; a separate anchor in `ViewDescription` (the camera scrolling inside a held canvas while the anchor stays) is a small change, but the cut state changes inside a square as well
(the cut versions `cut700.904...` and `cut700.0.1...` alternate within one square, at the half of the square and at the in-front lines), so "the anchor changes square every 0.3 s" under-counts
the changes. The table above is why.

## The partition, built (2026-11-05, fifth pass)

Role: implementer (performance), Track C. The three steps of the plan above, then the canvas. Each was gated alone (parity harnesses, world gate against one
capture taken before the first edit, window tests, probes); the numbers are in the roadmap log. **What changed**, in the order of the plan:

1. **Lazy sight.** `pz-vision` has `SightSquares` (what a line walk reads squares through), `LazyBlock` and `LazySight` (could-see and can-see of the squares
   asked, one line walk each, remembered); the eager field and the server are untouched. The renderer keeps the line rules' squares per chunk revision
   (`SightSquareCache`) and its player sight is the lazy one when the world keeps its squares (the window), the eager field otherwise (the harness
   listings, the world gate). `SquareFacts` lost its two sight fields; `SquareMap::could_see`/`can_see` answer.
2. **The square map per chunk revision.** `SquareMap` is the list of the chunks that cover the picture's area (`ChunkFacts`, 64 squares times three
   levels, kept per revision by `SquareFactsCache::chunk_facts`), cut off at the area's own edge so that the wall runs and the "belongs to no
   building" test see exactly what the old map held.
3. **Plain sprite lists per square.** `frame/gather.rs`: a square's list when no rule touches it is made once per chunk revision and shared
   (`world/neutral_lists.rs`); a picture makes again only the squares a cut flag is on or beside (`FLAG_READERS`, five offsets derived from what `look_of` reads and
   tested against it), the squares within two squares of a collapsed building that hold a roof edge (`COLLAPSE_REACH`, tested), and squares with an open door
   (never kept; none in the window's world). Placement skips the work that only the player's neighbourhood or the furniture rule needs: the covering pieces are looked
   for in the player's few squares, and the furniture late pass is skipped when no sprite can be furniture of the square order. A square draws the same
   list whether it is kept or made, which `partition_probe` shows on random camera paths.
4. **A persistent atlas that holds a canvas.** A canvas of a 1920 by 1080 window has about 5,600 sprites that do not fit a 4096 by 4096 persistent atlas that also
   holds the sprites of earlier canvases, so every canvas fell back to packing and uploading a whole atlas of its own (25 ms of CPU, all 89 canvases of the bench).
   The persistent atlas is 8192 by 8192 now (335 MB of video memory with its depth pictures; 8192 is the GPU's default side limit): the same step takes 1 ms.
5. **Part of a canvas drawn again.** When the camera moves and the cut of the walls near it changes, the scene thread works out the picture of the held
   canvas's own rectangle for the new camera, finds the changed sprites by comparing it with the held one (`PictureMap::changed_region`), and draws
   again only the sprites that meet their bounding rectangle: the canvas is copied, the rectangle cleared (scissor, a clear triangle that resets colour, depth and
   stencil) and the sprites drawn over it with the depth references the canvas was made with (`WorldPainter::repaint`, `FrameMaker::change_canvas`). Pixels outside
   the rectangle are those of sprites that are the same in the same order, so they are the same; the result is checked against the exact picture of the window
   before it is used, and any doubt (the window left the canvas, a depth key out of range, a rectangle over two fifths of the canvas, the check failing) draws the canvas whole.

### Measured

`check_bench` (CPU only: the scene thread's check of the held canvas against the exact picture, with `--warm` the path has been walked once before; `r_ero_c`, release, a pan there and
back in 14 pixel steps, 294 steps; load average 14 to 20 on 32 cores). Median / 90th / 95th percentile in ms of the **check of the newest camera**, then of the **answer** (the check, plus the canvas
drawn after a failed check, CPU part only):

| State | 1920x1080 check | 1920x1080 answer | 1280x720 check | 1280x720 answer |
|---|---|---|---|---|
| before (end of the fourth pass) | 15.4 / 17.7 / 18.8 | 15.6 / 67.0 / 70.9 | 10.2 / 13.1 / 13.9 | 10.6 / 47.1 / 49.7 |
| step 1, lazy sight | 10.4 / 13.5 / 13.9 | 10.7 / 58.0 / 63.1 | 6.0 / 9.0 / 9.6 | 6.1 / 37.3 / 39.6 |
| step 2, square map per chunk | 5.1 / 9.9 / 10.7 | 5.2 / 49.4 / 52.8 | 4.7 / 7.1 / 7.5 | 4.8 / 31.8 / 33.9 |
| step 3, plain lists | 1.19 / 2.13 / 2.27 | 1.21 / 33.1 / 35.0 | | |
| steps 4 and 5, atlas | 1.12 / 1.67 / 1.76 | 1.13 / 5.60 / 5.84 | | |

The check of an unchanged canvas is **1.0 to 1.1 ms (95th percentile 1.4 ms) at 1920x1080** and 0.8 ms (1.2) at 1280x720 in the final state (`faithful`; the table's last row was taken
at load average 16): the target of about 1 to 2 ms p95 for an anchor or camera step is met for the check. A step that needs the canvas changed costs the scene thread about 3 to 4 ms of CPU
for the list of the canvas's rectangle and its comparison plus 0.15 ms to record the redraw (`canvas_probe`: 63 redraws of 0.14 ms each; a canvas drawn whole records in 4 to 12 ms), so
the 95th percentile of the answers is 4.5 ms at 1080p and 3.5 ms at 720p in the CPU-only bench. The player's default profile (`faithful-cosmetic`) checks in 2.9 ms (1080p) and 2.0 ms (720p),
because the furniture rule's late pass is a global step (2.3 ms), and needs a canvas on half the steps (below).

The window client on the hidden display (`cadence.py`, Xvfb, release, `r_ero_c`, load average 15 to 17; the time the scene thread took to answer each camera, then the interval between new
exact pictures):

| Window, pan | Before (fourth pass) interval median / p90 / p95 | Final: answer median / p90 / p95 | Final: interval median / p90 / p95 | New canvases of pictures |
|---|---|---|---|---|
| 1280x720, 600 px/s | 14.2 / 30.3 / 61.8 | 1.7 / 7.7 / 14.3 | 16.6 / 17.8 / 19.7 | 83 of 363 |
| 1280x720, 1200 px/s | 15.1 / 60.7 / 67.5 | 1.7 / 10.7 / 12.8 | 16.6 / 18.5 / 22.8 | 109 of 362 |
| 1920x1080, 600 px/s | 26.1 / 85.0 / 91.9 | 2.4 / 26.7 / 27.8 | 25.8 / 27.9 / 30.7 | 60 of 228 |
| 1920x1080, 1200 px/s | 26.2 / 89.3 / 100.3 | 2.4 / 33.1 / 36.3 | 26.4 / 33.6 / 36.1 | 75 of 219 |
| 1280x720 debug, 600 px/s | 42.5 / 245.6 / 285.2 (third pass) | 6.3 / 10.4 / 30.8 | 16.5 / 21.0 / 23.8 | 15 of 191 |
| 1280x720 debug, 1200 px/s | | 5.8 / 22.6 / 74.7 | 17.5 / 23.7 / 44.1 | 24 of 143 |

(The "before" column is the fourth pass's cadence measured at the start of this one, the same way; the intervals are now bound by the display path of the hidden display, not by the scene thread:
16.6 ms is the client's 60 Hz hold, and at 1080p the X server's copy of the picture makes a present cost about 25 ms.) The answers of the cameras that need a canvas still take 27 ms at 1080p on
Xvfb with or without the part redraw (`--whole-canvases`: 28 ms), while `canvas_probe` measures the redraw call at 0.14 ms of CPU: the same submit waits for the main thread's present, which holds the
queue on the hidden display (the likely cause; a real display, which the agent may not use, was not available to show it). Debug build: the check is still 3.5 to 3.9 ms of cut-away plan (no
optimisation in the plan's own crate), a picture every 16.5 ms.

### What the work found

- **The furniture rule makes a window's picture depend on the window.** In the player's default profile (`faithful-cosmetic`) a sprite listed after a late furniture sprite of its square is painted
  late, but only when the earlier sprite is inside the window (`place_sprites` skips sprites outside it before it looks at the later ones). A canvas, which is larger, therefore
  disagrees with the exact picture of the window at the squares on its edge, and the canvas falls back to a window-sized one that is useless a step later: 151 of 294 steps need a canvas
  in that profile against 89 in `faithful`. Making the late status independent of the window (set the flags before the clip) fixes it, and changes 6 of the 342 shots of the world gate
  (the `*_furniture` probes: 60 to 831 pixels each, all at the window's edge). It was tried and **taken out again** because the gate must stay identical; the owner decides whether the cosmetic
  profile gets the fix (then a new baseline for those probes).
- **The wait of a submit on the hidden display.** See above; it is why a window measurement on Xvfb cannot show a scene thread faster than the display's present.
- **First visits.** The check of a camera that goes into unvisited ground pays for loading chunks (0.6 to 0.8 ms), decoding sprite pages (1 to 1.5 ms on average, 12 ms at the
  95th percentile) and making the plain lists of the new chunks. Loading ahead of the camera on the scene thread's idle time would hide it, but the order in which chunks are made decides
  some plants (quirk Q065), so a prefetch must keep the order of the picture's own requests; not built.

### What is left (the floor)

The check is now the cut-away plan (0.4 ms), the lists (0.5), the placement (0.35) and the comparison; each still walks every square of the window once. Going under 1 ms means keeping the placed
sprites per chunk and recomputing only the squares the plan touches (a placement cache, and a check that compares the touched squares of the held canvas with those of the new camera instead of
building the whole list), and recording a canvas change without the list of the canvas's whole rectangle (the 4 ms). Stencil batching (the tile id as a vertex attribute) is not
possible with the dynamic stencil reference the stock's tile rule needs: a render bundle cannot set it, so the 11,000 draw calls of a whole canvas stay; the part redraw makes that rare.
The cosmetic profile's window dependence (above) needs the owner's decision. The stock client's frame with a moving camera was not measured (the stock client oracle holds the client
lock and 5 GB, and less than 10 GB were free).

## The window dependence of the player's profile, fixed (2026-11-05, sixth pass)

Owner decision (2026-11-05, "use what you think is best"): the picture does not depend on the window, and the few shots that changed get a new baseline.

**The fix.** `place_sprites` (`frame/build.rs`) kept three pieces of state per square while it walked the square's sprite list: a late furniture sprite already seen (the sprites after it
go late), the first ordinary sprite of the tile, and whether the square has a late sprite (for the lamp glow). A sprite outside the window was skipped before the state was updated, so
the later sprites of its square were treated differently in a window that reached the early one and in a window that did not. The clip against the window now comes after the state is
updated: a sprite outside the window still counts as present for the later sprites of its square. Nothing else moved. The map of a picture (`Placement`) also holds `first_in_tile` now,
so the check of a canvas compares everything the draw reads.

**Proof that the picture is window independent** (`partition_probe`, CPU, and `canvas_probe --pairs`, pixels; both profiles):

- `partition_probe`: for every random camera and facing, the sprite lists of the window's rectangle and of two random rectangles that hold a random crop of the window (reaching 0 to 700
  pixels beyond the crop on every side) must be the same in the crop, in order, with the same passes, fades, shifts and first-of-tile flags, under the window's depth references (a canvas is
  drawn with them; the tie biases of roof-edge sheets depend on the northmost row of the picture, which is part of the picture's own references, not of the furniture rule). The check
  has teeth: with the old order of the clip it reports 124 of 300 cameras in `r_ero_c` and 182 of 300 in `r_house_out` (`faithful`; most of them the first-of-tile flag, which the old map
  did not hold and which has no pixel effect) and, in `faithful-cosmetic`, also the late order of the sprites after a furniture sprite outside the window.
- `canvas_probe --pairs N`: for N random cameras, facings, window sizes (640x480 to 1920x1080) and canvases of random size and place that hold the window, the window's part of the canvas
  (drawn with the window's references) against the exact picture of the window, pixel for pixel.

**Canvases needed** (`check_bench --steps 294 --step-pixels 14 --warm`, `r_ero_c`, 1920x1080, a pan there and back; "canvases" are the camera steps whose held canvas no longer stood in
for the exact picture): `faithful-cosmetic` 151 of 294 before, **89** after; `faithful` 89 before and after. The two profiles now need a canvas on the same steps. `moving_exact.py` (0 inexact; it prints the canvases drawn whole): `faithful-cosmetic` whole canvases before / after 89 / 10 (1280x720 walking), 84 / 37 (sprinting), 88 / 15 and 82 / 31 (1920x1080); with `--canvas-memory reduced` 17, 54, 19, 38, also 0 inexact.

**Memory fallback for the canvas.** `CanvasBudget::choose(max_texture_side, free_video_bytes)` (`frame/canvas_budget.rs`) picks the side of the persistent atlas and the largest canvas side:
8192 (the atlas is 335 MB with its depth picture) and half a window of margin when the texture limit allows 8192 and at least 1.5 GiB of video memory is free (or cannot be told), else
4096 (84 MB) and a quarter of a window of margin; no side beyond the device's texture limit. The free memory is read at start (`gpu/video_memory.rs`: the amdgpu counters in sysfs,
`nvidia-smi` for an Nvidia adapter, `MemAvailable` for an adapter that shares system memory). `--canvas-memory auto|full|reduced` of the client pins it. The picture is the same at
both sizes (numbers in the roadmap entry); only the number of canvases drawn whole changes.
