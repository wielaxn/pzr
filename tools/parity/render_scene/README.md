# Harness render_scene

Picture comparison of the vanilla renderer's offscreen output with the stock screenshots of the same scenes, through
`tools/imgdiff.py` (RMSE, luma SSIM, changed-pixel share, grid regions, exact sidecar positions). Tier `free`: what is
checked is a measured limit per scene, **not parity**. Ledger rows touched: `render.projection.sprite.001`,
`render.order.sametile.001`, `render.visibility.levels.001`, `render.visibility.building.001`, `render.lighting.square.001`.

```
engine:  cargo run -p pz-render-vanilla --release --example vanilla_offscreen -- \
           --scene-list tools/parity/render_scene/scenes.txt --out .local/engine/render_scene --run-id render_scene
compare: python3 tools/parity/render_scene/compare.py [--report-only] [--json OUT]
check:   python3 tools/parity/render_scene/compare.py --self-test
runner:  python3 tools/parity.py run render_scene
```

Every shot of the goldens `rend-g1` to `rend-g5` and of the fresh-state runs `fresh-*` is compared, against the one run that `[compare.golden_for]` names for its scene (the others are skipped), except: shots whose scene has zombies (7) or draws the player
(19), because characters are not drawn yet, and the three stale golden shots of `rend-g3` (see render_projection). That is
93 shots of 20 scenes (the other runs' shots of the same scenes are not counted twice). `imgdiff.compare` writes a report per shot under `.local/reports/imgdiff/render_scene/<run>_<shot>/`
(`report.html` with swipe, overlay, heatmap and the regions); open the ones you want to look at. Each shot must also have
sidecar positions equal to the stock's (0 px).

## Provisional limit changes

Every limit that was raised (or lowered, for a floor) and not yet returned, with its reason and its return condition. Thresholds only
tighten; a raise is allowed only as a marked provisional one at the exact measured value (no margin beyond rounding), with a return
condition. Updated 2026-11-05 (harness author, after render round 2); the door-state input and the round 3 moves are in the section "Render round 3" at the end. Marks in `scenario.toml`: `PROVISIONAL RAISE` or `PROVISIONAL part`.

**First: the real picture regressions of render round 2, all one cause: open interior doors.** The stock opens the interior doors of
eligible houses at random at world start (about 0.66 per door; the same states in every scene of one golden run, different between runs;
open door = the sprite two places after the placed one, drawn at alpha about 0.6: spec `objects.md` D4 to D10,
`tests/oracle/render/check_door_open.py --states RUN` prints them). Our scene draws every door closed, and since round 2 draws the west
doors from their skin, so they are brighter than before and further from the stock's open ones. The offscreen example has no way to set door
states yet (`crates/render-*`, not editable here), so these four limits are raised, each at the exact measurement. Return condition for
all four: **the render scene reads door states from the golden run** (then the limits go back to the "before" column or below).

| Scene (golden) | Limit | Was | Now (exact measured) | Before round 2 (same masked method) | Share that is doors |
|---|---|---|---|---|---|
| r_indoor (fresh-indoor) | max_rmse_percent | 18.9 | 18.97 (18.964) | 18.855 | +0.109 |
| r_int_house_b2 (int-g1) | max_rmse_percent | 7.7 | 8.22 (8.2194) | 7.586 | +0.633 (ssim 0.9422 to 0.9408, changed 7.067 to 6.963 stay within their limits) |
| r_int_office (int-g1) | max_rmse_percent | 9.6 | 9.62 (9.6172) | 9.569 | +0.048 |
| r_int_office (int-g1) | max_changed_percent | 11.5 | 12.23 (12.2248) | 11.355 | +0.870 |
| r_int_items_office (int-g3) | max_rmse_percent, max_changed_percent | 5.3, 7.2 | 4.82 (4.816), 6.98 (6.973): **tighter than before** | 4.778, 6.646 | +0.038, +0.327 are doors |

`r_int_items_office` needs no raise any more: its golden run carries the red ERROR box (below), and with the box left out the measurement
(4.82 percent RMSE) is under the old limit (5.3). The limit is set at the new measurement, so it contains the door share above; it is marked
provisional only for that part, and it falls by that part when the return condition is met. The same box mask tightened `r_int_items_b3`
(RMSE 13.30 to 13.15, SSIM 0.879 to 0.884, changed 15.4 to 14.02) and `r_int_items_b5` (4.78 to 4.35, 0.950 to 0.955, 6.9 to 6.44).

**Other provisional entries that are still open** (all from earlier changes, not touched by the 2026-11-05 change except the first):

| Scene | Limit | Was, now | Reason | Return condition |
|---|---|---|---|---|
| r_ero_b_clock90 | max_partly_covered_px | 41, 46 (exact) | five more pixels that no sprite covers completely after the tree depth rule; likely a tree crown edge, not investigated | a render implementer has looked at them and fixed them or named the cause (Q081 sampling) |
| r_sprites | max_partly_covered_px | 22, 87 | cut-away change of 2026-11-04 (edges of the loaded area, tree fade) | unchanged from that entry: the cause is understood and fixed or accepted by the owner |
| r_indoor_full | min_all_pixel_sharp_ratio | 1.17, 1.083 (floor lowered) | ours has fewer extra edges than before the cut-away walls | Q081 and fog of war built (2026-11-04 entry) |

**Retired by the metric change of 2026-11-05:** the twelve raises of `max_seam_score` of round 2, the fourteen of the cut-away change and the
four of the erosion wiring (see the older sections below, kept as history): no scene has a limit on the old thin-line score any more (see
"Stray-line score"), so there is nothing to return for them.

## Measured (2026-11-03, render follow-up: before and after)

Before: the first renderer (no final pass, linear sampling, no lamps, map grass overlays) against the same references as
after. After: final pass F2 and F1, nearest sampling at zoom 1.0, bilinear elsewhere, lit wall lamps, grass overlays of the
default start. RMSE and "changed" (share of pixels with a channel difference above 16 of 255) are percent of the whole frame,
SSIM is imgdiff's luma SSIM; ranges are over the shots of a scene. Reference run per scene: `[compare.golden_for]` in
`scenario.toml` (fresh-state runs for object state, `rend-g1` and `rend-g3` for r_sprites, r_zoom and r_roof_z1, which have
far fewer black squares).

| Scene (reference run) | Shots | RMSE before | RMSE after | SSIM before | SSIM after | Changed before | Changed after |
|---|---|---|---|---|---|---|---|
| r_sprites (rend-g1) | 26 | 20.8 to 21.2 | 22.6 to 23.1 | 0.529 to 0.532 | 0.640 to 0.641 | 46.8 to 48.2 | 37.6 to 37.8 |
| r_zoom (rend-g1) | 18 | 12.5 to 21.9 | 12.9 to 24.1 | 0.412 to 0.553 | 0.502 to 0.691 | 38.2 to 56.4 | 25.6 to 44.8 |
| r_indoor_fullvis (rend-g3) | 1 | 16.9 | 17.5 | 0.657 | 0.697 | 46.7 | 35.9 |
| r_light_dusk (rend-g3) | 1 | 24.7 | 26.4 | 0.399 | 0.415 | 54.4 | 52.8 |
| r_light_night (rend-g3) | 1 | 23.8 | 25.4 | 0.397 | 0.414 | 54.1 | 51.9 |
| r_roof_z1 (rend-g3) | 1 | 9.4 | 10.3 | 0.766 | 0.778 | 22.6 | 17.5 |
| r_light_dusk2 (rend-g5) | 1 | 21.4 | 22.9 | 0.486 | 0.504 | 48.8 | 46.2 |
| r_light_night2 (rend-g5) | 1 | 21.4 | 22.9 | 0.486 | 0.504 | 48.8 | 46.2 |
| r_cam (fresh-cam) | 17 | 12.5 to 32.4 | 12.9 to 34.0 | 0.213 to 0.557 | 0.246 to 0.696 | 37.6 to 83.8 | 26.9 to 81.5 |
| r_doorway (fresh-doorway) | 1 | 7.1 | 5.5 | 0.819 | 0.903 | 23.4 | 11.0 |
| r_house_out (fresh-house-out) | 1 | 16.6 | 15.8 | 0.579 | 0.651 | 47.8 | 38.8 |
| r_indoor (fresh-indoor) | 1 | 22.2 | 23.7 | 0.560 | 0.564 | 57.4 | 61.5 |
| r_indoor_full (fresh-indoor-full) | 1 | 23.3 | 24.9 | 0.591 | 0.612 | 52.5 | 46.7 |
| r_light_dark (fresh-light-dark) | 1 | 21.4 | 22.9 | 0.486 | 0.504 | 48.8 | 46.2 |
| r_light_E (fresh-light-e) | 1 | 21.4 | 23.1 | 0.485 | 0.511 | 50.0 | 46.6 |
| r_light_full (fresh-light-full) | 1 | 31.3 | 32.9 | 0.235 | 0.268 | 81.7 | 79.4 |
| r_light_N (fresh-light-n) | 1 | 22.6 | 22.3 | 0.419 | 0.515 | 53.6 | 46.0 |
| r_light_W (fresh-light-w) | 1 | 21.8 | 21.6 | 0.452 | 0.522 | 49.2 | 44.1 |
| r_order (fresh-order) | 10 | 31.6 to 32.0 | 33.2 to 33.6 | 0.088 to 0.229 | 0.121 to 0.260 | 82.7 to 89.3 | 80.4 to 87.0 |
| r_order_stack (fresh-order) | 7 | 31.8 to 31.9 | 33.5 | 0.221 to 0.225 | 0.254 to 0.258 | 82.9 to 83.6 | 80.5 to 80.9 |

SSIM rises in every scene and the changed share falls in every scene but one (r_indoor: the stock shows the room cut away and
its interior, we draw walls and roof). RMSE rises where a large part of the stock frame is in another state than ours, because
the final pass's contrast (1.2) scales a fixed content mismatch; it falls where the frames agree (r_doorway 7.1 to 5.5).
`bias.py ROWS.json` prints the mean signed colour difference (ours minus stock, 0 to 255) outside the stock's black areas:
r_doorway R +0.9, G -1.8, B -1.7; patches of siding, brick and roof of r_doorway are within 1.2 of 255 mean bias and 1.0 mean
absolute error. In scenes where the stock draws the house south of the player without its roof (r_sprites, r_zoom, r_cam,
r_order, r_light_*) the bias is -14 to -42 because we draw a dark roof where the stock shows a lit interior. It is not a
brightness error: the 18 sprites of `tests/oracle/render/check_final_pass.py` on our frames are at 0.3 to 0.5 mean absolute error where nothing
covers them.

The spec's floor (docs/design/parity-policy.md) is 90 percent similarity, here read as 100 minus RMSE percent with SSIM above
0.9. r_doorway reaches it (RMSE 5.5, SSIM 0.90, 89.8 percent of the non-black pixels within 16 of 255). No other scene does,
for the reasons below.

## Seam checks (2026-11-03)

RMSE, SSIM and the changed share do not see a one-pixel structure (the diagonal dotted grid on the roof of `r_doorway` moved
them by a hundredth of a percent), so each shot has three more numbers, with a limit per scene in `scenario.toml`
(`max_stray_score` since 2026-11-05, before it `max_seam_score`; `max_partly_covered_px`, `max_lamp_glow_under_roof_px`), all printed by `compare.py` and kept in the rows of
`--json`:

- **Thin-line score** (`seams.py`, against the stock picture; since 2026-11-05 printed only, the limit is on the stray-line score below): pixels per 10,000 whose luma difference to the stock is a
  line or speck one or two pixels wide (the difference minus its 5 by 5 median is above 12 of 255) on ground where the two pictures
  agree broadly (5 by 5 median of the absolute difference below 4). Broad differences (a missing plant, another room, a shadow)
  do not count. Measured before and after the seam fix: r_doorway 47.4 to 40.1 (light specks 24.5 to 17.2), r_house_out 37.2 to 36.0,
  r_zoom up to 180.4 to 69.3, r_cam up to 183.2 to 64.4, the others within 1 (the rest is one-pixel placement differences of window
  frames, table edges, plants).
- **Partly covered pixels** (our frame only, written by the example into `meta.json`): the world is drawn twice over a dark and over a
  light background; a pixel whose final colour moves by 3 to 249 of 255 with the background is covered only in part by sprites (a hole or a
  faint seam between sprites; a pixel nothing covers moves by 255 and is not counted). 0 to 62 per shot after the fix (the edges of the map's
  loaded area and the tree fade).
- **Lamp glow under a roof** (our frame only): pixels of lit-lamp glows that show where a sprite of a level above the player's covers the
  picture. 358 pixels in each `r_light_*` shot before the fix, 0 after; the limit is 0.

- **Lit lamp must still show** (`min_lamp_glow_px`, r_doorway only): the glow pixels of the lit wall lamp beside the door (10700, 9382)
  in our frame, 868 measured, limit at least 800, so that hiding lamps under roofs cannot hide this one too.

**Cause** (found by experiment, written in `spec/render/draw-order.md` O2a and `spec/render/final-pass.md` S2): two things made
the seams. (1) On roofs: depth was counted at 63.75 levels per tile step, so the planes of neighbouring tiles differed by a quarter
level and a faint edge pixel (alpha 1 to 12 of 255) of the tile drawn first was nearer than the opaque pixel of the next tile and cut
a one-pixel hole in it; the wall behind showed through as the diagonal dotted grid. With 64 levels the planes tie exactly and the later
drawn tile wins. Putting 63.75 back (shader constant only) gives r_doorway a thin-line score of 47.7 again against 40.2. (2) On floors and
at zoom factors other than 1.0: tile quads were sampled bilinearly at the window's pixel grid, which fringes every diamond edge; now the
world is drawn at zoom 1.0 on whole pixels and scaled by a triangle filter (r_zoom 180.4 to 69.3, r_cam 183.2 to 64.4). The lamp glow
under the roof (Li7) was drawn in a pass over everything; it is now ordered with its own tile.

## Measured before and after the seam fix (2026-11-04)

Before: the table above (render follow-up, nearest sampling at zoom 1.0 but depth at 63.75 levels, bilinear sprites at other zooms,
lamp glow over everything). After: the current renderer, same references and same method. Ranges are over the shots of a scene.
Thin-line score is `seams.py` (pixels per 10,000); before values are known for the four scenes the seam fix measured, "same" for the
others (within 1, measured by the fix). Lamp glow under a roof: 358 pixels before in every `r_light_*` shot, 0 after everywhere.

| Scene | RMSE before / after | SSIM before / after | Changed before / after | Thin-line before / after |
|---|---|---|---|---|
| r_sprites | 22.6 to 23.1 / 22.7 to 23.1 | 0.640 to 0.641 / 0.640 to 0.641 | 37.6 to 37.8 / 37.6 to 37.8 | same / 51.8 to 53.4 |
| r_zoom | 12.9 to 24.1 / 12.8 to 24.1 | 0.502 to 0.691 / 0.519 to 0.755 | 25.6 to 44.8 / 22.7 to 43.9 | up to 180.4 / 24.7 to 69.3 |
| r_cam | 12.9 to 34.0 / 12.8 to 34.0 | 0.246 to 0.696 / 0.246 to 0.755 | 26.9 to 81.5 / 22.8 to 81.5 | up to 183.2 / 10.1 to 64.4 |
| r_doorway | 5.5 / 5.48 | 0.903 / 0.905 | 11.0 / 10.9 | 47.4 / 40.1 |
| r_house_out | 15.8 / 15.8 | 0.651 / 0.652 | 38.8 / 38.7 | 37.2 / 36.0 |
| r_roof_z1 | 10.3 / 10.2 | 0.778 / 0.785 | 17.5 / 17.3 | same / 20.9 |
| r_indoor_fullvis | 17.5 / 17.5 | 0.697 / 0.698 | 35.9 / 35.9 | same / 38.5 |
| r_indoor, r_indoor_full | 23.7, 24.9 / 23.7, 24.9 | 0.564, 0.612 / 0.564, 0.612 | 61.5, 46.7 / 61.5, 46.7 | same / 1.8, 29.0 |
| r_light_dark, E, N, W, full | 22.9, 23.1, 22.3, 21.6, 32.9 / 22.9, 23.1, 22.4, 21.6, 32.9 | 0.504, 0.511, 0.515, 0.522, 0.268 / 0.504, 0.512, 0.515, 0.522, 0.268 | 46.2, 46.6, 46.0, 44.1, 79.4 / same | same / 22.5, 23.6, 43.5, 35.1, 11.0 |
| r_light_dusk, night, dusk2, night2 | 26.4, 25.4, 22.9, 22.9 / same | 0.415, 0.414, 0.504, 0.504 / same | 52.8, 51.9, 46.2, 46.2 / same | same / 54.5, 54.4, 22.4, 22.7 |
| r_order, r_order_stack | 33.2 to 33.6 / 33.2 to 33.6 | 0.121 to 0.260 / 0.121 to 0.260 | 80.4 to 87.0 / 80.4 to 87.0 | same / 3.0 to 11.2 |

The global scores barely move (the seam fix is one-pixel structure plus zoomed triangle filtering: the zoomed shots gain up to 0.06 SSIM),
which is why the thin-line score exists. The thin-line scores of the light and sprite scenes are dominated by one-pixel placement
differences of things we draw slightly differently (window frames, table edges, plants, the roof of the house the stock draws roofless),
not by seams; the crops of stock, before and after in `.local/renders/seams/` show the roof and grass without the grid and dots.

Reproduce the crops (stock, before, after) in `.local/renders/seams/`; the limits are regression guards at the measured level and only
tighten.

## Sharpness and ties (2026-11-04)

The owner judged our pictures slightly blurrier than the stock's. `tools/sharpness.py` measures, on the same rectangle of both
pictures, the variance of the Laplacian, the gradient (mean and 90th percentile), the 10 to 90 percent rise width of edge steps and
the power in four bands of the 1-D spectrum, and reports ours / stock. `extra_checks.py` puts three kinds of check into this harness:

- `[sharpness.<scene>]` regions of things both pictures draw alike (siding, brick, roof tiles, flat grass, pavement, a gutter edge),
  limits 0.95 to 1.05 on the Laplacian and gradient ratios and 0.90 to 1.10 on the highest band; a region that touches a square where
  the stock lists vegetation we do not draw is an error. `[limits.<scene>]` `min_sharp_ratio` and `max_sharp_ratio`: the frame-wide
  Laplacian ratio over the pixels that are not the stock's black, not near missing vegetation, and where the two pictures show the same
  colours (zoom 1 shots). Measured: regions 0.983 to 1.000, frames 1.005 to 1.08.
- `max_roof_edge_specks` with `roof_edge_bands`: light single pixels of ours that the stock does not have beside them (`specks.py`),
  along the roof edge of `r_doorway` (8 before the tie rules, 0 after) and `r_house_out` (6, 0).
- `[patches.<scene>]`: pixels that differ from the stock by more than 40 of 255 in a small rectangle: the chair leg of `r_doorway`
  (27 wrong pixels in the 5 by 28 strip before, 0 after).

The thin-line limits of twelve scenes were tightened with the same change (the depth tie rules of `spec/render/draw-order.md` O4b move
`r_doorway` 40.1 to 39.3 and `r_house_out` 36.0 to 35.3). The finding: F2 is right (a sweep of its weight 0, 1/12, 1/6, 1/4, 1/3 gives
Laplacian ratios 2.0, 1.5, 1.0, 0.7, 0.5 on the same-content regions), and the whole-scene impression of blur is foliage and ground detail
that ours lacks (frame ratios 0.4 to 0.75 over all pixels, 1.0 to 1.08 over same-content pixels). Crops (stock, ours before, ours
after, ours without F2, enlarged eight times) are in `.local/renders/sharpness/`.

Two options of the offscreen example find the sprite pair behind a stray pixel: `--probe X,Y` lists every sprite pixel that covers
a world-picture pixel in drawing order, with its tile key, level, alpha, depth picture grey and depth level; `--ties DIR` writes
`<shot>.tsv` with every pixel where the two nearest sprites of different tiles are within two depth levels.

## The limits and why

`scenario.toml` `[limits.<scene>]`: first set from the first measurement; re-set after the table above (reasons in the file
header): SSIM minimum raised, a changed-share limit added, the RMSE limit kept where it still holds and dropped (on purpose,
for owner review) where it does not. They guard against a change that makes any scene worse; they are not parity and must not
be raised to make a change pass. Lower them when the renderer improves.

## What accounts for the distance (so a reader does not hunt for a bug)

1. **Black squares in the stock frames** (never-seen squares, `spec/render/lighting.md` Li5; 14 to 42 percent of the pixels
   of r_cam, r_order, r_light_*, r_indoor, r_house_out). We draw every square lit when lighting is off. With lighting on we use
   the cone of `spec/render/visibility.md` F1 with no gradient at its edge and no line-of-sight blocking (Li2 gradient, the
   darkness of "could see" squares: not built; this is the -37 to -42 bias of r_light_*).
2. **The house south of the player at 10690, 9377**: the stock draws it without roof and with its interior in r_sprites,
   r_zoom, r_cam, r_order, r_light_* (old and fresh runs), we draw the roof (open: R-roofhistory, R-cutaway).
3. **Cutaway walls** of the player's room are not drawn (B2), so r_indoor and r_indoor_full show walls where the stock shows the
   room.
4. **Erosion**: only the grass overlays of the default start are dressed (E2, E3 with a position hash for the per-square
   number); plants, bushes and trees are the map's sprites, so grass-bordering plants differ (r_doorway: the flowers and
   foliage).
5. **Characters, shadows, items** are not drawn (the shots that show them are left out), the lit lamps follow a view cone
   without line of sight (a lamp the stock does not show lit can show lit here), and a few squares of the stock world are not
   in the map files (the wooden structure at 10694 to 10698, 9378).


## Threshold policy (owner-confirmed 2026-11-03)

In 12 scenes the RMSE limit was replaced by a stricter SSIM minimum and a changed-share maximum, because the (correct)
contrast pass scales mismatches caused by things we do not draw yet. This is a condition, not a loosening: the RMSE values
measured before the final pass (listed in the table above as "before") are the targets, and the RMSE limit comes back for a
scene as soon as the causes are fixed (black never-seen squares in the stock reference, the roofless house, the light
gradient, erosion plants, characters, shadows, items). The 90 percent floor is: SSIM of at least 0.90 over the pixels the
stock frame shows (never-seen black masked), plus a changed-share limit, with the vision cone compared separately
through the `visibility` rows. Thresholds only ever tighten.

## Erosion (2026-11-04, ledger `render.erosion.*`)

The world source now dresses level 0 with the exact results of `pz-erosion` (the hash grass is gone). The draw table comes from
`.local/cache/erosion/draw-table.bin` (`python3 tools/erosion_prepare.py`); without it no erosion objects are drawn and the sidecar says so.
What the harness checks beyond the pictures:

- `[erosion_survey.<name>]` (`extra_checks.py`): for every square of the stock's survey box (57 by 57, level 0, `r_ero_a`, `r_ero_b`, `r_ero_c` at the
  default start; `r_ero_a` and `r_ero_b` for January, April, October and clock 90) the erosion-family objects of the stock's listing equal ours,
  exactly. Other objects of the listing (doors, loot, the wooden structure, trash) are not erosion and are left out. Spring and autumn plant pictures
  follow the load order of the run (Q065); the squares that differ only in that picture number are counted apart and limited (`max_plant_picture_squares`).
  Measured: default 0, January 0, clock 90 0, April 35 and 38, October 35 and 32.
- `[compare.variants.<name>]`: the picture of `r_ero_b` in the worlds that start in January, April, October and with clock 90, rendered by the extra probes of
  `scenario.toml` into `.local/engine/render_scene_<name>/`, against the stock survey of the same world; limits `[limits.r_ero_b_<name>]`.
- `min_all_pixel_sharp_ratio`: Laplacian energy ours / stock over every pixel except the stock's black ones, a floor that missing plants, bushes and trees
  pull down (`r_roof_z1` 0.43, `r_cam` 0.73, `r_light_*` 0.63 to 0.75, `r_doorway` 0.98). It did not rise sharply with erosion because the stock frames of those
  scenes differ in more than vegetation (a roofless house with its lit interior, black unseen squares, the climate's light).

Before (hash grass) and after, RMSE percent / SSIM: `r_ero_b` 10.44 / 0.661 to 3.13 / 0.949; `r_ero_c` 15.39 / 0.728 to 15.12 / 0.779; `r_doorway` 5.47 / 0.905 to
4.94 / 0.934; `r_house_out` 15.77 / 0.652 to 15.48 / 0.701; January `r_ero_b` 4.78 / 0.963. `r_ero_a` is not compared as a picture: the stock cuts the house away round the
hidden player and ours draws its roof (B1). Crops are in `.local/renders/erosion/`. Limits raised by this change (owner to confirm) are listed at the top of the limits in `scenario.toml`.


### Provisional limit increases (2026-11-04, erosion wiring)

Five limits were raised: `max_seam_score` r_zoom 69.8 to 71.6, r_cam 64.9 to 67.3, r_light_N 44.0 to 47.2, r_light_W 35.6 to 36.4, and
`max_partly_covered_px` r_zoom and r_cam 69 to 96. Cause: vegetation now adds ground where both pictures agree and the one-pixel metric
counts differences there; about 300 r_light_N pixels are the chain-link fence (stock mesh about 5 percent darker). These are
provisional: each limit returns to its previous value when the fence question and the bush-edge depth tie (R-treebush) are solved.


## Interior scenes, stack offsets, late pass, cut-away walls, tile overlays (2026-11-04)

New in this harness: the ten interior scenes of `tests/oracle/render/interior_scenes.tsv` (`r_int_house_a`, `b2` to `b6`, `r_int_office`, `r_int_items_*`; goldens `int-g1`
and `int-g3`, limits set after measuring), the 34 cut-away scenes of `scenes_cut.txt` (goldens `cut-g5a`, `cut-g5b`, `cut-g4`; rendered by the first probe into
`.local/engine/render_scene_cut/`), and three object checks of `extra_checks.py`: `[cutaway.*]` (our cut flags against the stock's: flags equal and extra flags),
`[stack_offsets.*]` (our height offset of every object against the stock's own, 37 of 37 nonzero), and the sidecar's `unsupported` list (floor items, loot, basement stamps).
Spec rules built: `objects.md` P2 (stack offsets), T1 to T3 (late pass, `draw-order.md` O4d and O4e, which retire the larger-x stencil rule), `cutaway.md` C1 to C7 and C9
to C16, `overlays.md` V3 to V6 (tile overlays: 1802 of 1805 objects equal the stock's).

Before and after, RMSE percent / SSIM (reference runs as in the first table; before = the table of the erosion wiring, after = 2026-11-04 end of session):
r_doorway 4.94 / 0.934 to 4.47 / 0.962; r_ero_c 15.12 / 0.779 to 4.32 / 0.942; r_sprites 22.5 / 0.676 to 6.0 / 0.93; r_roof_z1 10.12 / 0.785 to 8.3 / 0.809; r_indoor_full 24.96 / 0.626
to 21.0 / 0.788; the ten interiors (against the renderer before this change, same references) 14.5 to 22.1 / 0.61 to 0.83 to 4.9 to 13.5 / 0.86 to 0.95 (`r_int_office` 15.9 to 9.6, `r_int_house_a` 14.5 to 5.2). Crops (stock, before, after) in
`.local/renders/stack_cutaway/`.

**Provisional limit changes of this change (owner to confirm; no limit was loosened to hide a worse picture, every one is a picture that agrees with the stock over a
larger area):** the thin-line limit `max_seam_score` was RAISED for `r_sprites` (53.9 to 57.3), `r_zoom` (71.6 to 102.5), `r_indoor_fullvis` (36.9 to 49.2), `r_light_dusk`,
`r_light_night`, `r_cam` (67.3 to 99.0), `r_house_out`, `r_indoor_full` (27.4 to 38.6), `r_light_E`, `r_light_full` (11.5 to 15.1), `r_light_N`, `r_order` (11.5 to 26.8),
`r_order_stack` (11.7 to 15.2), `r_ero_c` (71.0 to 86.1); `max_partly_covered_px` of `r_sprites` (22 to 87); `min_all_pixel_sharp_ratio` was LOWERED for `r_cam`, `r_light_dark`,
`r_light_full` and `r_indoor_full` (1.17 to 1.083, ours now has fewer extra edges than before). Cause: the thin-line score counts one or two pixel wide differences only where the
two pictures agree broadly; with the roofs, walls and overhangs the stock does not draw gone, the agreeing area grew and the edge differences that were always there (sub-pixel
sampling, Q081) now count. They return to their old values when Q081 and fog of war are built. All other limits of the changed scenes were tightened to the new measurement.


## Tree depth, faint ties, west doors (2026-11-05, ledger `render.order.tree.001`, `render.order.ties.faint.001`, `render.objects.door.001`)

Three separable rules of `RenderRules` (`pz-render-shared` `rules.rs`): `trees_have_one_depth` (draw-order.md O4c), `faint_roof_edge_pixels_lose_to_the_south` (O4b (d), Q082, off in the
faithful setting) and `west_doors_from_skin` (objects.md D2a, Q076). Since 2026-11-05 the rules are `pz-settings` switches (`quirk-tree-single-depth`, `fix-faint-roof-ties`, `quirk-west-door-skin`); the offscreen example
reads them from `--profile NAME` and `--setting SLUG=true|false` (the old `--rule` option is gone); the harness runs `--profile faithful`. New `[patches.*]` checks: `r_ero_b/spruce_crown` (the small spruce of the owner's crops, x 1020 to 1180, y 0 to 200: 1,529 pixels more than 40 of 255 off the stock before, 428
after) and `r_doorway/west_door` (door patch: 745 before, 8 after).

Before and after (RMSE percent / SSIM / thin-line score; before = the run at the start of the session, after = the renderer with the three rules, faint-ties off):

| Scene | RMSE | SSIM | Thin-line |
|---|---|---|---|
| r_ero_b (ero-e0) | 3.13 / 2.87 | 0.949 / 0.951 | 124.1 / 125.5 |
| r_ero_b clock90 (ero-e5) | 3.29 / 3.08 | 0.947 / 0.949 | 122.9 / 124.4 |
| r_ero_b jan, apr, oct | unchanged | unchanged | unchanged |
| r_doorway | 4.47 / 4.33 | 0.962 / 0.963 | 37.9 / 39.1 |
| r_house_out | 15.29 / 15.25 | 0.730 / 0.731 | 36.1 / 36.9 |
| r_indoor_full, r_indoor_fullvis | 21.02 / 21.01, 10.84 / 10.80 | 0.788 / 0.789, 0.890 / 0.891 | 38.5 / 39.4, 49.2 / 51.7 |
| r_indoor | 18.85 / 18.96 | 0.680 / 0.680 | 1.8 / 1.8 |
| r_int_house_a, b3, b4, b5, b6 | 5.19 / 5.05, 8.17 / 8.07, 8.21 / 7.94, 6.87 / 6.72, 13.10 / 13.06 | 0.947 / 0.948, 0.929 / 0.930, 0.919 / 0.920, 0.942 / 0.943, 0.856 / 0.858 | 56.3 / 59.3, 66.0 / 67.1, 54.1 / 54.1, 49.0 / 49.9, 72.2 / 73.6 |
| r_int_house_b2, r_int_office | 7.59 / 8.22, 9.57 / 9.62 | 0.942 / 0.941, 0.884 / 0.883 | 43.1 / 43.3, 86.0 / 85.7 |
| r_int_items_b3, b5, office | 13.52 / 13.30, 4.90 / 4.78, 5.27 / 5.31 | 0.879 / 0.881, 0.951 / 0.953, 0.940 / 0.939 | 45.2 / 46.3, 43.7 / 45.1, 77.0 / 76.7 |
| r_tree_far (player drawn, not compared) | pixels more than 40 of 255 off the stock 408,579 / 399,174 | | |

The thin-line score rises where a rule made a region agree with the stock: that region now counts as ground where the two pictures agree broadly, and the one-pixel differences along door
edges and foliage edges (sub-pixel sampling, Q081) are counted there. The limits of those scores were NOT raised in this change; 16 limits fail (listed in the roadmap entry of 2026-11-05):
the seam limits of twelve shots (`r_ero_b` and its clock90 variant among them) and the RMSE limits of four (`r_indoor`, `r_int_house_b2`, `r_int_office`, `r_int_items_office`, where the stock draws the door open and ours draws it closed, now
brighter: QUESTIONS R-dooropen). Limits tightened by this change (measured values of 2026-11-05, only where the metric improved): RMSE, SSIM and changed share of r_doorway, r_ero_b
(and clock90), the r_int_* scenes, r_indoor_full, r_indoor_fullvis, r_house_out. Provisional raises of earlier rounds (erosion wiring and cut-away change above) are unchanged.


## Stray-line score (2026-11-05, harness change; replaces the thin-line limit)

**The problem.** The thin-line score counts one or two pixel wide differences only where the two pictures already agree (5 by 5 median of the
absolute difference below 4). So when trees, doors and roofs start to agree, their edges enter the agreeing ground and the score rises while the
picture gets closer: after render round 2 twelve limits failed, and of 124 new thin-line pixels in `r_doorway` only 10 were inside the door; the
rest were one-pixel offsets of edges that both pictures draw (sub-pixel sampling, Q081). A limit on a number that rises when the picture improves
can only be raised, never tightened, so it cannot guard anything.

**The metric.** `seams.stray_score`: the thin-line pixels that **the stock picture does not explain**, per million pixels of the frame. A pixel
counts when (1) it is a thin-line pixel as before, and (2) the stock has no edge (a luma step of 20 of 255 across the pixel, horizontal or vertical)
and no thin line of its own (its luma more than 12 from its 5 by 5 median) within one pixel. A one-pixel offset of an edge both pictures draw is
not stray (the stock has the edge); a line or dot of ours on ground where the stock has nothing is. Two things were tried and dropped: dividing by
the agreeing area (the new area is dense in edges, so the ratio rose too: `r_house_out` 56.6 to 57.6 per 10,000 of agreeing area, `r_ero_b` 154.3 to 155.6) and counting only
the pixels where ours has a line and the stock has none (it keeps the round 2 growth near zero but is 4 times less sensitive to a fringe over textured grass, `r_ero_b` 1.2 to 18.5 per 10,000 against the stray rule's 13 to 889 per million).
Constants: `STOCK_EDGE_TOL` 20 (12 caught the dotted roof grid 6 times less well; 30 and 45 let the new door and tree edges in), `EXPLAIN_RADIUS` 1.
The old score is still computed, printed beside the new one (`stray ... (old thin-line ...)` in every summary line, both in the rows of `--json`)
and no limit uses it; remove it when nobody reads it any more.

**It still catches the seams it was made for.** Same renderer as now with the depth step put back to 63.75 levels (the roof grid of
`draw-order.md` O2a, built in a scratch copy of the tree, the shader constant the only change), all 105 shots, against the same stock pictures:

| Shot | Stray now | Stray with the seam defect | Old thin-line now / with the defect |
|---|---|---|---|
| r_doorway | 4.3 | **333.1** | 39.1 / 46.9 |
| r_house_out | 9.8 | **102.0** | 36.9 / 39.0 |
| r_ero_c | 25.0 | **90.1** | 86.1 / 90.9 |
| r_roof_z1 | 11.9 | 20.6 | 20.6 / 20.7 |
| r_int_house_b4 | 15.2 | 27.1 | 54.1 / 56.1 |

32 of 105 shots exceed their new limit with the defect in (the others are not affected by the depth step). The older frames of the render follow-up
(`.local/renders/dev2`, bilinear sampling at every zoom, and `.local/renders/cone`, roof dots and fringes) score, against the same stock pictures:
`r_cam__zoom150` 1,645 (dev2) and 310 (cone) against 155 now, `r_cam__zoom250` 3,033 and 606 against 269, `r_zoom__z150_empty` 1,832 and 300 against 158,
`r_zoom__z250_empty` 3,046 and 609 against 276, `r_house_out` 215 (cone, roof dots) against 9.8. The old thin-line score gave 7 to 34 on those frames,
because they disagree with the stock broadly and so little ground counted: it was blind where the picture was worst. Zoomed out (0.25 to 0.75) the old frames
score lower than now for the same reason; the new score is silent where the pictures disagree broadly, as the old one was (so the first check there stays the
`r_zoom` SSIM). Lines drawn over a current frame (a one-pixel fringe along every tile edge, the lattice of diamonds, scratch run): luma minus 20: `r_ero_b` stray 13 to 889 against old
125 to 329; `r_doorway` 4.3 to 5,739 against 39 to 326; `r_cam__base` 4.3 to 1,783 against 15 to 137. Luma minus 10 (a faint fringe): `r_ero_b` 13 to 50 (old 125 to 123, blind),
`r_doorway` 4.3 to 90 (old 39 to 40.5), `r_cam__base` 4.3 to 12 (old 15 to 16). Negative run: the harness on the 63.75 frames fails (20 messages shown at most: `r_zoom` z050, `r_doorway`,
`r_house_out`, and others).

**Round 2 and the new score** (before: `--rule trees=off --rule west-doors=off`; after: the renderer of 2026-11-05; per million; limits are the maximum of the shots, rounded up to 0.1):

| Scene | Old thin-line before / after (per 10,000) | Stray before / after | New limit |
|---|---|---|---|
| r_sprites (26 shots) | 57.2 / 57.2 | 17.4 / 17.4 | 17.4 (per shot) |
| r_zoom (18) | 102.5 / 102.5 | 274.5 / 275.6 | 275.7 (per shot, 14.2 to 275.7) |
| r_cam (17) | 99.0 / 99.0 | 268.0 / 269.1 | 269.1 (per shot, 3.4 to 269.1) |
| r_order (10), r_order_stack (7) | 26.7 / 26.7, 15.2 / 15.2 | 246.3 / 246.3, 8.7 / 8.7 | 246.4, 8.7 (per shot) |
| r_doorway | 37.9 / 39.1 | 2.2 / 4.3 | 4.4 |
| r_house_out | 36.1 / 36.9 | 7.6 / 9.8 | 9.8 |
| r_ero_b, r_ero_c | 124.1 / 125.5, 86.1 / 86.1 | 13.0 / 13.0, 25.0 / 25.0 | 13.1, 25.0 |
| r_ero_b jan, apr, oct, clock90 | (jan 70.0, apr 131.0, oct 109.6, clock90 123.3 / 124.4) | jan 4.3, apr 6.5, oct 2.2, clock90 (not measured before) 16.3 | 4.4, 6.6, 2.2, 16.3 |
| r_indoor, r_indoor_full, r_indoor_fullvis | 1.8 / 1.8, 38.5 / 39.4, 49.2 / 51.7 | 19.5 / 19.5, 14.1 / 15.2, 15.2 / 14.1 | 19.6, 15.2, 14.2 |
| r_roof_z1 | 20.6 / 20.6 | 11.9 / 11.9 | 12.0 |
| r_light_dusk, night, dusk2, night2, dark | 56.0, 55.6, 20.4, 20.5, 20.5 (same after) | 4.3, 5.4, 8.7, 8.7, 8.7 (same after) | 4.4, 5.5, 8.7, 8.7, 8.7 |
| r_light_E, N, W, full | 24.1, 47.3, 35.1, 15.0 (same after) | 3.3, 13.0, 8.7, 4.3 (same after) | 3.3, 13.1, 8.7, 4.4 |
| r_int_house_a, b2, b3, b4, b5, b6, office | 56.3 / 59.3, 43.1 / 43.3, 66.0 / 67.1, 54.1 / 54.1, 49.0 / 49.9, 72.2 / 73.6, 86.0 / 85.7 | 36.9 / 38.0, 66.2 / 60.8, 23.9 / 22.8, 15.2 / 15.2, 80.3 / 87.9, 55.3 / 64.0, 80.3 / 80.3 | 38.0, 60.8, 22.8, 15.2, 87.9, 64.1, 80.3 |
| r_int_items_b3, b5, office | 45.2 / 46.4, 43.7 / 45.1, 77.0 / 76.7 | 38.0 / 55.3, 90.1 / 92.2, 62.9 / 62.9 | 55.4, 92.3, 63.0 |

What moved: the old score rose in 12 scenes by 0.2 to 3.0 points; the stray score moved by at most 2 pixels in every scene except four
(`r_int_items_b3` +17, `r_int_house_b6` +9, `r_int_house_b5` +8, and `r_int_house_b2` -6, down); `r_doorway` +2, `r_house_out` +2, `r_int_house_a` +1. The risers are one-pixel lines the
stock draws soft (a door frame edge that falls from 70 to 51 over three pixels, a step of 19 across two, just under the edge step of 20; in `r_int_items_b3` it is the 16 pixels of one vertical
line at x 1106, y 40 to 71, checked in the crop; the lines of b5 (x 1008) and b6 (x 1052) are of the same kind, not looked at): they are door agreement, not seams, and the limits contain
them. The new limits are the first on this metric, so they are baselines, not raises. A round that makes a wall or a door agree better can still raise the stray score by
a few pixels; the limit is then raised with a note, never silently.

The limit key is `max_stray_score` (per million pixels, the largest of the scene's shots) and, for scenes of many shots at different zooms, `[limits.<scene>.max_stray_score_by_shot]`.
Self-test: `python3 tools/parity/render_scene/seams.py --self-test` (also run by `compare.py --self-test`): identical pictures score 0; an edge shifted by a pixel is a thin-line
pixel and not stray; dots and a line on flat ground are stray (22 dots counted exactly); a broad difference is neither; a picture with twice the agreeing ground and the same
edge offsets has more thin-line pixels and the same (zero) stray count.

## The red ERROR box of the golden runs (2026-11-05)

Ten golden runs (`cut-g1`, `cut-g2`, `cut-g3a`, `cut-g4`, `cut-g5a`, `cut-g5b`, `fade-g1`, `int-g2`, `int-g3`, `tex-g1`) hold 93 final screenshots with the red "ERROR"
box of an oracle mod bug in the bottom-right corner (x 1180 to 1279, y 684 to 719, border colour 204, 0, 0). `scenario.toml` `[compare] error_box_runs` lists the runs; for a shot of
a listed run whose corner shows the box (`tools/oracle/lua_errors.py box_in_pixels`), `imgdiff.compare(..., ignore_rects=...)` leaves the 100 by 36 pixels out of RMSE (taken over the
other pixels), SSIM (windows that touch the box are dropped), changed share and the regions, and the seam scores take the stock pixels there from ours. A clean re-capture of a listed run
is not masked, a run that is not listed never is. The summary prints masked and unmasked RMSE once per scene. Among the compared shots only the three `r_int_items_*` of `int-g3` are
masked (RMSE unmasked to masked: b3 13.30 to 13.15, b5 4.78 to 4.35, office 5.31 to 4.82); the 34 cut-away scenes of `scenes_cut.txt` are checked on their cut flags, not as pictures,
so no cut limit changes (the mask is ready for the day they are). `imgdiff.py` has the general option (`ignore_rects`, self-tested).


## Render round 3: cut-away picture fixes (2026-11-06, implementer)

What changed in the renderer: window and door pieces through the mask rows of the hole (cutaway.md C17 to C19), corner posts by the neighbour test (C21), rugs, lamp glow and curtains (C22, C23, C24b), a piece of several squares fading whole near the player (C14), our own line of sight (vision.md V10 to V12) with the door states of the golden run, and open doors drawn (objects.md D4 to D10). Crops of stock, before, after, heat map and overlay for the owner are in `.local/renders/round3/`.

**Probe inputs.** `door_states.py` (first probe) writes `.local/engine/door_states/<folder>/<scene>.tsv` from the golden run of each scene; the probes pass `--door-states-dir`. The cut-away probe also passes `--stock-can-see` for its three golden runs: could-see is ours, can-see is the stock's recorded flag, because the indoor cone depends on the light of the player's room (vision.md V16) which is not built (QUESTIONS `render.vision.cone.indoors`). Interior scenes without a listing use the default cone.

**The 34 cut-away frames against the stock** (before: render round 2 renderer, after: now; the cut scenes are checked on flags and rules, not as pictures, so no limit uses these numbers; error box masked; stray score per million):

| Scene | RMSE before / after | SSIM before / after | Changed before / after | Stray before / after |
|---|---|---|---|---|
| r_cut_a_1 | 3.85 / 3.08 | 0.955 / 0.964 | 5.97 / 4.84 | 9.8 / 8.7 |
| r_cut_a_2 | 3.91 / 2.86 | 0.955 / 0.967 | 7.22 / 4.72 | 17.4 / 13.0 |
| r_cut_a_3 | 7.35 / 6.43 | 0.930 / 0.949 | 8.68 / 5.80 | 46.7 / 38.0 |
| r_cut_a_n | 5.11 / 5.24 | 0.947 / 0.961 | 7.02 / 5.09 | 35.8 / 29.3 |
| r_cut_b2_1 | 9.01 / 5.56 | 0.908 / 0.933 | 12.01 / 8.84 | 54.3 / 59.7 |
| r_cut_b2_2 | 7.86 / 4.37 | 0.923 / 0.960 | 11.77 / 5.82 | 73.8 / 77.0 |
| r_cut_b2_3 | 8.53 / 4.72 | 0.940 / 0.961 | 6.81 / 5.22 | 164.9 / 180.1 |
| r_cut_b3_1 | 3.97 / 3.10 | 0.955 / 0.971 | 6.54 / 3.62 | 78.1 / 90.1 |
| r_cut_b3_2 | 4.32 / 3.32 | 0.964 / 0.975 | 4.90 / 2.79 | 97.7 / 99.8 |
| r_cut_b3_3 | 6.33 / 4.15 | 0.943 / 0.967 | 8.16 / 5.08 | 60.8 / 60.8 |
| r_cut_b4_1 | 5.00 / 4.72 | 0.957 / 0.966 | 5.25 / 3.98 | 137.8 / 124.8 |
| r_cut_a_e | 4.50 / 4.52 | 0.956 / 0.970 | 5.58 / 3.52 | 31.5 / 27.1 |
| r_cut_a_w | 4.38 / 4.52 | 0.957 / 0.970 | 5.48 / 3.54 | 35.8 / 29.3 |
| r_cut_b4_2 | 6.13 / 4.39 | 0.934 / 0.958 | 8.17 / 4.76 | 53.2 / 89.0 |
| r_cut_b5_1 | 4.68 / 2.92 | 0.954 / 0.974 | 6.08 / 2.44 | 91.1 / 121.5 |
| r_cut_b5_2 | 4.86 / 3.47 | 0.946 / 0.970 | 7.11 / 3.91 | 143.2 / 111.8 |
| r_cut_b6_1 | 3.77 / 2.38 | 0.964 / 0.980 | 4.48 / 2.14 | 38.0 / 32.6 |
| r_cut_b6_2 | 3.70 / 2.74 | 0.970 / 0.978 | 3.69 / 2.65 | 80.3 / 80.3 |
| r_cut_off_1 | 11.02 / 8.23 | 0.866 / 0.903 | 15.56 / 10.82 | 39.1 / 62.9 |
| r_cut_off_2 | 3.60 / 3.23 | 0.951 / 0.957 | 4.67 / 3.44 | 74.9 / 72.7 |
| r_cut_off_3 | 12.81 / 5.15 | 0.865 / 0.947 | 15.44 / 5.78 | 79.2 / 94.4 |
| r_cutout_e1 | 2.73 / 2.04 | 0.976 / 0.986 | 3.34 / 2.33 | 6.5 / 9.8 |
| r_cutout_e2 | 3.32 / 2.96 | 0.965 / 0.975 | 4.48 / 3.50 | 8.7 / 9.8 |
| r_cutout_n1 | 22.74 / 21.90 | 0.565 / 0.595 | 47.72 / 43.94 | 9.8 / 5.4 |
| r_cutout_n2 | 28.35 / 28.26 | 0.392 / 0.402 | 65.24 / 63.71 | 7.6 / 14.1 |
| r_cutout_ne | 4.04 / 4.04 | 0.945 / 0.945 | 5.99 / 5.99 | 9.8 / 9.8 |
| r_cutout_nw | 3.62 / 3.22 | 0.964 / 0.972 | 5.49 / 4.51 | 18.4 / 15.2 |
| r_cutout_s1 | 6.35 / 1.63 | 0.943 / 0.985 | 7.59 / 2.34 | 13.0 / 8.7 |
| r_cutout_s1l | 8.66 / 6.09 | 0.570 / 0.598 | 30.34 / 26.31 | 552.3 / 639.1 |
| r_cutout_s1r | 5.16 / 1.91 | 0.941 / 0.977 | 7.52 / 2.84 | 146.5 / 166.0 |
| r_cutout_s2 | 8.81 / 6.09 | 0.933 / 0.956 | 7.64 / 5.39 | 77.0 / 73.8 |
| r_cutout_s3 | 4.89 / 2.10 | 0.941 / 0.980 | 8.03 / 2.86 | 6.5 / 47.7 |
| r_cutout_w1 | 5.03 / 2.69 | 0.948 / 0.976 | 6.75 / 2.87 | 7.6 / 5.4 |
| r_cutout_w2 | 3.37 / 1.53 | 0.971 / 0.985 | 3.25 / 1.50 | 1.1 / 1.1 |

Mean over the 34: RMSE 6.86 to 5.19, changed share 10.66 to 7.82 percent. Per rule (`check_cutaway.py --pictures`, mean share of differing pixels, pooled over the 34 frames; target at most 0.10): C17 0.463 to 0.057, C18 0.622 to 0.057, C19 0.600 to 0.111, C21 0.970 to 0.055, C22 0.222 to 0.052, C23 0.770 to 0.120. Per run the checker prints cut-g5a: all at most 0.10 except C19 0.12; cut-g5b: C17 0.10, C18 0.11, C19 0.19, C21 0.11, C22 0.08; cut-g4: C23 0.12. The remainder is in the scene, not in the rule: the double-door frames and the post of `r_cut_off_1` have corpses and shelving the world does not hold behind them, the curtains of `r_cutout_s1*` have different grass and loot behind them, `walls_commercial_02_1` (a storefront glass piece the stock draws whole at alpha 0.4) is not a C17 piece.

**Limits that moved.** Tightened: most limits of most scenes (see `scenario.toml` comments `measured ... (2026-11-06, render round 3)`); the interiors with open doors most (RMSE r_int_house_b2 8.22 to 2.60, b4 8.0 to 5.96, b5 6.8 to 3.42, b6 13.1 to 3.18, r_int_items_b5 4.35 to 2.69, r_int_office 9.62 to 9.51, SSIM and changed share alike), the thin-line limits of `r_cam`, `r_order`, `r_light_*`, `r_sprites` at zoom 1 (r_cam 4.4 to 2.2 at the base shot). Of the four provisional raises of round 2: `r_int_house_b2` and `r_int_office` returned (below their "before" column: 2.60 against 7.59, 9.51 against 9.569), `r_indoor` did not (19.09 against 18.855 and the provisional 18.97) and `r_int_items_office` is worse (6.88 / 7.42 against 4.82 / 6.98).

**Raised, provisional (2026-11-06, exact measured values; each is marked in `scenario.toml`).**

| Scene | Limit | Was | Now | Cause | Return when |
|---|---|---|---|---|---|
| r_int_items_office | RMSE, SSIM, changed | 4.82, 0.942, 6.98 | 6.88, 0.936, 7.42 | our line of sight has one square more than the game at a shadow edge, so two wall squares of the office front wall are cut that the stock leaves whole (QUESTIONS `render.vision.boundary.offices`); the scene has no stock listing | the boundary rule of vision.md V13 |
| r_int_items_b3 | RMSE, SSIM, changed, stray | 13.15, 0.884, 14.02, 55.4 | 14.04, 0.865, 14.44, 68.4 | same kind (cut flags without a stock listing; stray is the open-door edges); RMSE is 14.6 with the doors closed | V13, door edge fitted |
| r_int_items_b5 | stray | 92.3 | 94.5 | open door edges | door edge fitted |
| r_int_house_a | RMSE | 5.1 | 5.18 | line of sight (V13) | V13 |
| r_int_house_b4 | stray | 15.2 | 36.9 | the open doors: one-pixel lines at the foot and side of the open door; crop checked, not a seam (RMSE 8.0 to 5.96) | door edge fitted (QUESTIONS `render.door.open.offset`) |
| r_indoor | RMSE | 18.97 | 19.1 | line of sight and the default cone in a room the stock cuts by its own cone | indoor cone (V16) |
| r_indoor_full, r_indoor_fullvis | stray (RMSE of fullvis 10.9 to 11.09) | 15.2, 14.2 | 27.2, 26.1 | a window piece and its outline in a wall the stock does not cut (cut flags without a listing) | stock listing of the scene |
| r_zoom z025, z050 empty and wall; r_cam zoom025, zoom050, zoom050_pos7525; r_order C and D | stray, per shot | 101.0, 205.1, 226.8; 108.6, 172.6, 192.1; 246.4, 229.0 | 106.4, 226.8, 249.6; 112.9, 194.3, 216.0; 265.9, 246.4 | zoomed out (0.25 to 0.5) the frame draws the cut squares of far chunks (C4b) with their outlines; after the triangle filter they are one-pixel lines where the stock's flags are unknown; the other zoomed shots fell (z150 158.5 to 131.3, z250 275.7 to 257.2) | a zoomed golden with cut flags |
| r_sprites | partly covered pixels | 87 | 89 | edge of the loaded area, `roofs_02_0` shot | a look at the 89 pixels |

The cut-away flag limits (`[cutaway.*]`) moved to the numbers of vision.md V14: inside_a extra 0 to 2, inside_b extra 26 to 4 (equal 184 to 183), outside extra 4 to 2.


World gate (docs/design/world.md section 5): `python3 tools/parity/render_scene/world_gate.py capture NAME` and `compare BASELINE NEW` prove that a change to the world layer altered no picture and no `*.squares.json` of the probes above.


## World seam W3 to W5 and W9 (2026-11-05, implementer; `docs/design/world.md` deviation 13)

What changed under the renderer: it reads the squares from `pz-world` (`WorldView`) instead of loading map files itself, the harness loads the chunks a picture reads (`areas_to_load`, ascending chunk row then column), the world builder places the basements and their access stamps, the sight comes from `pz-vision`. Every probe passes `--seed pzr`, the sidecar carries `seed`, and `compare.py` fails a shot whose seed is not its golden run's with "wrong comparison" (the golden's seed is `args.seed` of its `meta.json`, `pzr` where a run records none; `ero-e4` is `other`). A new probe renders `r_ero_a` and `r_ero_b` with `--seed other` into `.local/engine/render_scene_seed_other`; its picture is compared with `ero-e4` (`[compare.variants.seed_other]`, limits `[limits.r_ero_b_seed_other]`), its erosion survey with the stock's (`[erosion_survey.seed_other]`, 0 squares differ).

**The world gate, step by step** (`world_gate.py`; captures under `.local/engine/world_gate/`; all on the RTX 5080, the machine has no 64-bit software adapter):

| Capture | Compared with | Result |
|---|---|---|
| `w3w4-off` (render reads `WorldView`, the three builders' chunk order reproduced, placement off) | `pre-w3` (the tree before, 174 shots) | IDENTICAL, 174 of 174 pictures and squares files |
| `w3w4` (placement on, as the builder does by default) | `pre-w3` | 147 of 174 shots differ (the stairs row is in the picture of every shot whose window reaches x 10694 to 10698, y 9378: the camera, order, sprite, zoom and light scenes; 24,268 pixels in the base camera shot); every differing square lies in the two access stamps, the building rectangle of house_a, the rooms of the new row or behind its walls; see below |
| `w4b` (chunks made in ascending order) | `w3w4` | 4 shots differ (April and October `r_ero_a`, `r_ero_b`), 131 squares, every difference is the number of a `d_plants_1_N` picture; the new probe folder is only in the new capture |
| `c1` (sight from `pz-vision`) | `w4b` | 0 pictures differ; 25 squares files differ in the `sight` column only (can-see now included where the cone differs, two could-see flags of `r_cut_off_1` fewer) |
| `final` (view interface, kept cut-away facts, final code) | `c1` | IDENTICAL, 176 of 176 |

The differences of `w3w4` against `pre-w3`, from the squares files: the sprite lists of 18 squares (10693 to 10698 at y 9378 and 10693, 10694 at y 9351 on levels 0 and 1, the access stamps of house_a and house_b2), the lifts of 12 of them, the building rectangle of house_a (10692, 9379, 8, 8 became 10692, 9378, 8, 9, as the stock's `cut-g5a` listing has it: 3,346 rows), the room and building of the new row (111 rows), the could-see flag of 273 squares behind the new walls, the cut flags of the row (y 9378, x 10694 to 10698). The stairs row now gets the stock's walls with no ground under them (the stock draws black there; ours draws the same black void).

**Effect on the numbers** (worst shot of a scene, before / after; the same method for both; limits tightened to the new measurement where the number improved):

| Scene | RMSE | SSIM (lowest) | Changed share |
|---|---|---|---|
| r_sprites (26) | 5.61 / 5.56 | 0.951 / 0.959 | 6.21 / 4.63 |
| r_cam (17) | 26.74 / 26.16 | 0.513 / 0.530 | 55.10 / 52.96 |
| r_order (10) | 26.15 / 25.57 | 0.253 / 0.268 | 67.16 / 65.35 |
| r_light_E, N, W | 21.41, 18.44, 17.20 / 20.50, 18.26, 17.00 | 0.663, 0.638, 0.632 / 0.674, 0.642, 0.636 | 33.69, 34.98, 34.24 / 32.79, 33.98, 33.25 |
| r_light_dark, dusk2, night2 | 21.09 / 20.92 | 0.683 / 0.686 | 30.14 / 29.15 |
| r_light_full | 24.73 / 24.10 | 0.565 / 0.583 | 49.71 / 47.55 |
| r_indoor_full, r_indoor_fullvis | 21.15, 11.09 / 21.07, 10.93 | 0.796, 0.898 / 0.803, 0.909 | 28.08, 14.55 / 27.17, 13.21 |
| r_zoom (18) | 7.61 / 7.63 | 0.696 / 0.698 | 15.10 / 14.29 |
| r_light_dusk, night | 16.11, 20.64 / 16.12, 20.65 | 0.649, 0.608 / 0.650, 0.608 | 28.44, 33.65 / 28.66, 33.87 (up) |

Cut-away flags against the stock (`[cutaway.*]`): inside_a 171 of 172 (2 extra), inside_b 183 of 184 (4 extra), outside 514 of 540 before the stairs row and 539 of 540 after it (2 extra); the numbers with sight from `pz-vision` are the same as with the render's own model.

**Provisional raises of this change** (27 lines in `scenario.toml`, each marked `PROVISIONAL RAISE ... world seam W3 to W5` with the exact measured value; no limit was raised that could be avoided: every other limit that moved was tightened to the new measurement, 65 of them):

| Limit | Scenes | Was, now | Cause | Return when |
|---|---|---|---|---|
| `max_partly_covered_px` | r_sprites, r_zoom, r_cam, r_light_dusk, night, dusk2, night2, dark, E, N, W, full, r_order, r_order_stack | 5 to 89, now 541 to 780 | the stairs row of house_a is a row of wall squares with no ground; the stock draws black there and so do we; the 545 more pixels (`r_sprites__empty`: 563 against 18, all in x 832 to 1100, y 576 to 700) are the soft edge of the walls against the void, found by drawing over two backgrounds | the unseen black squares are drawn as the stock does (fog of war, Q081), so no sprite edge meets the background |
| `max_stray_score` | r_light_E 2.2 to 6.6; r_order C and D empty 265.9, 246.4 to 285.4, 261.6; r_sprites JUMBOXXL 14.2 to 35.9; r_zoom z075 empty, z150 wall; r_cam zoom075, zoom150 (+1 each); `r_ero_b_seed_other` 13.1 to 17.4 | | the new wall edges: one-pixel lines where the stock has the brick piece we lack at one square of the row (ours draws the void, the stock a brick wall: its stamp square has more than the world lists, not investigated). The seed probe: our picture is identical for `pzr` and `other` (0 pixels differ); the two golden pictures differ by dither in 284,345 pixels (none by more than 16), which moves the stray score | the brick square is found; for the seed probe: none, the limit is the exact measure of the golden noise |
| `max_changed_percent` | r_light_dusk 28.44 to 28.67, r_light_night 33.65 to 33.88 | +0.23 | the structure is drawn lit in a night frame where the stock's is dark (the vision cone of those scenes is not the stock's) | the light of the player's room (V16) |
| `min_all_pixel_sharp_ratio` | r_indoor_full 1.083 to 1.08 | | the ratio falls toward 1 as more of the picture agrees with the stock | the same condition as its earlier lowering |

Everything else in the failing list of the first run after the world seam was one cause: the row of walls and its void.

**Per-chunk facts and frame times** (client, release, RTX 5080, `client_window` case `keys`, a pan of about one second): the readback and the upload of the picture were about 1 ms of a pan frame here (the GPU is idle); the 77 ms measured before were 55 ms of the cut-away map (13 ms square facts, 38 ms line walks of the old sight model), 5 ms squares, 0.6 to 47 ms new sprites from the packs, 2 ms atlas. After the sight moved to `pz-vision` the whole cut-away map took 13 ms (measured with the same timers), and a pan frame about 27 ms; with the square facts kept between pictures (`SquareFactsCache`, used by the client's path only, not by the parity harness) a pan frame is about 23 ms (the first picture of a run, with the sprite packs loading, is about 0.72 s). Pan frames, one run each: 77 ms before (timers, this tree), 27 ms after the sight change, 23 ms with the kept facts; as the harness counts (all drawn pictures of the `keys` case, first one included): 0.129 s on 2026-11-04, 0.104 s before the sight change, 0.036 s now.



## Render switches, profiles and the player default (2026-11-05, implementer)

Every probe of `scenario.toml` (and of `render_projection`, and the offscreen reference of `client_window`) passes **`--profile faithful`**: the picture the limits above are
measured on. The example's own default is `faithful` too. The client's default is `faithful-cosmetic` (the player's look: the same content and order, the zoom filter
replaced by nearest at every zoom, stray art pixels closed, ground cover kept behind objects). `faithful` leaves all the switches that change a pixel off, so its pictures
are byte-identical to the renderer before the switches existed: `world_gate.py compare pre-settings final2` reports 176 shots compared, 0 differ (the settings wiring alone
was checked the same way, `pre-settings` against `step2`, 176 shots, 0 differ). See `docs/design/engine-settings.md` and `cargo run -p pz-render-shared --example render_settings`
for the table of every switch under the three profiles.

**The stock's late pass (Q081a, Q081b), measured.** The two extras `extra-late-pass-bilinear` and `extra-late-pass-shift` (spec `edges-and-shadows.md` E3, E4, E3a) are off in every
profile. Turned on in `faithful` they move the numbers toward the stock (105 shots of the main scene list, mean per shot; `compare.py --report-only`, door states of the main folder):

| Variant | RMSE | SSIM | Changed | Thin-line (`seam_score`) | Stray score |
|---|---|---|---|---|---|
| neither (the harness picture) | 11.944 | 0.7991 | 20.524 | 46.93 | 55.64 |
| both on | 11.866 | 0.8033 | 19.752 | 30.61 | 55.43 |

RMSE falls in every scene (r_ero_b 0.63, r_int_house_b6 0.48, r_int_house_b2 0.44, r_ero_c 0.21, r_sprites 0.11, r_doorway 0.11), SSIM rises in every scene. The **stray score** does not
fall everywhere: r_int_house_b2 52.1 to 186.6 (its limit is 52.1), r_ero_c 25.0 to 32.6, r_int_items_b3 68.4 to 85.7, r_order +6.8 on average; so the extras stay out of the
`faithful` profile until the owner or the coordinator has looked at those limits (thresholds only tighten). The two extras alone change nothing visible: the bilinear read of a
texel centre is that texel, and a nearest read of the shifted place is the unshifted texel (the shifted variants are in `.local/engine/variants/`: `bilinear_only`, `shift_only`).
Not built: the tree fade and outline (E5, E6: the fade zone is not measured, R-tree) and the character shadow (E7: characters are not drawn yet).

**Crops** (`.local/renders/cosmetic/`, 8x or 12x, nearest): `chair_stock_faithful_cosmetic.png` and `eave_stock_faithful_cosmetic.png` (stock | faithful | strays closed), zoom crops
`zoom150_*` and `zoom075_*` (faithful | cosmetic). Strays only (`fix-sprite-strays-depth-holes`, `fix-sprite-strays-exact-ties`) change 26 pixels of `r_doorway`: the chair pixel
(703, 308) and its three neighbours, and 11 pixels of the eave at two places; the rest of the frame is byte-identical to `faithful`.

**Furniture in square order (Q115, 2026-11-05).** `fix-furniture-in-ordinary-pass` (leaf `faithful.render.cosmetic.furniture-in-ordinary-pass`, kind `Cosmetic`: off in `faithful`, on in
`faithful-cosmetic` and `clean`) paints tiles whose geometry is `Translucent` (crates, pallets, the telephone) in square order with the ordinary objects instead of in the late pass;
windows, doors, curtains and the near-player fade stay late. `faithful` is byte-identical to before (`world_gate.py compare pre-furniture post-furniture`: 176 shots, 0 differ). Variants of
the five scenes it touches (`compare.py --report-only`, door states of the main folder; "off" is `--profile faithful-cosmetic --setting fix-furniture-in-ordinary-pass=false`):

| Scene | RMSE faithful | RMSE player default, off | RMSE player default, on | Stray score faithful / off / on |
|---|---|---|---|---|
| r_ero_c | 4.09 | 4.09 | 4.12 | 25.0 / 25.0 / 23.9 |
| r_doorway | 4.01 | 4.01 | 4.03 | 4.3 / 4.3 / 4.3 |
| r_house_out | 15.25 | 15.25 | 15.26 | 9.8 / 9.8 / 9.8 |
| r_int_house_a | 5.07 | 5.07 | 5.04 | 31.5 / 31.5 / 34.7 |
| r_indoor_full | 21.07 | 21.07 | 21.06 | 27.1 / 27.1 / 30.4 |

Against the committed old frame `.local/engine/erosion_a/r_ero_c.png`: the crate box (835,240,965,320) has 910 differing pixels in `faithful` (and with the switch off) and 0 with it on; the
window box (880,60,1010,200) 0.0033 mean absolute difference off and 0.0093 on; the electrical box (960,160,1000,215) 0.000 both. Crops (8x, nearest): `.local/renders/cosmetic/furniture_crate_8x.png`
(old, faithful, player default, stock, and the differences), `furniture_window_ebox_8x.png`, `furniture_telephone_8x.png`.

**Furniture order check (2026-11-05, after the owner saw a broken chair leg).** Painting every translucent tile in square order (first version of Q115) made 67 of the 132 main shots worse than the faithful picture by at least 50 pixels (sum over the list: 13,923 pixels worse and 20,660 better; one cause: two late-pass sprites of different squares, such as a plastic chair and the table leg or wall beside it, no longer covered each other in list order; in `r_cut_a_1` a whole bath tub vanished). The switch now keeps furniture that shares a drawn pixel with another late sprite or other furniture of another square in the late pass; lone furniture (the crate in grass) stays in square order. Remaining worse pixels over the 132 shots: 3,263 (against 4,100 better), over the 34 cut-away shots 1,356 (against 1,214), nearly all at crates and pallets (the intended difference from the stock) and grass blades beside them; the crate box of `r_ero_c` is still 0 pixels from the old frame. `furniture_strays.py OFF_DIR ON_DIR [--run cut-g5a ...]` lists the worse and better places; `compare.py` runs it as a check: two extra probes render the scene lists with `--profile faithful --setting fix-furniture-in-ordinary-pass=true` into `render_scene_furniture` and `render_scene_cut_furniture`, `[furniture_order]` of `scenario.toml` limits the worse pixels per shot (default 60, six shots with their exact measurement) and holds three patches on the chair legs (`r_doorway` 0 and 5 pixels, `r_indoor_full` 0). Against the first version the check fails in 63 shots (over its limits) and in all three patches.
RMSE of the player default after the fix against the stock (faithful, then player default): r_ero_c 4.09, 4.10; r_doorway 4.01, 4.01; r_house_out 15.25, 15.25; r_int_house_a 5.07, 5.06; r_indoor_full 21.07, 21.07. Crops (8x nearest, stock, off, on before the fix, on after): `.local/renders/cosmetic/furniture_fix_*_8x.png`.

## Jumbo trees (2026-11-07, owner report of tile-clipped orange foliage)

`r_spawn_foliage` (the spawn house of the replay content, the red maple of 10768, 9774 six squares from the camera) and `r_spawn_foliage_far`
(the same tree from 16 squares, zoom 2.5, goldens `foliage-spawn-1` and `foliage-spawn-far`, default start date, made with
`tools/oracle/screens.py --dwell`). Before the fix every sprite whose frame is not 128 by 256 (the jumbo and XXL trees) was drawn with
the default frame's anchor, so an 896 by 1024 crown lay 384 pixels right and 768 pixels below its trunk and was cut into tile diamonds by the floors in front of
it (stock against ours at zoom 2.5: 16.47 percent of the pixels changed by more than 24 of 255, RMSE 8.58, SSIM 0.762); the frame is centred on the tile with its
bottom on the south corner (spec QUESTIONS, R-jumbo), after: 8.08 percent, RMSE 6.22, SSIM 0.902 (3.25 percent outside the faded crown). What stays different is
the tree fade (R-tree): the stock draws the crown of a tree near the player at alpha about 0.1 with an outline, and shows a stump where it is gone (`r_spawn_foliage`
is 11.0 percent changed, RMSE 7.53, because we draw the whole crown there).

Update 2026-11-08 (jumbo trees): the centred frame applies to tree objects only (the object's picture is a tile of type `tree`); the jumbo pictures a scene places as plain objects (`r_sprites`) keep the default anchor and pass again. The shots that still fail with the fade not built (20, listed in the roadmap log of 2026-11-08) fail for that and no limit was changed; `[limits.r_spawn_foliage]` stays provisional.

## The tree fade (2026-11-08)

The fade of trees near the player is built (`pz-render-shared` `logic/world/trees/fade.rs`, the painter's `tile.wgsl`; spec `edges-and-shadows.md` E6). Oracle scenes
`r_tf_*` (run `tf-grid-1`; not compared by this harness: they are measurement scenes read by `tests/oracle/render/check_tree_fade.py`). Before and after
of the shots that carry trees, rmse percent with the limit, stray score with the limit: r_ero_b 11.18 then 2.18 (2.88), 134 then 14.1 (13.1);
r_ero_c 5.07 then 2.90 (4.09), 25.0 then 23.9 (25.0); r_roof_z1 passes (rmse 5.83, ssim 0.888); r_doorway 4.082 then 4.02 (4.02);
r_spawn_foliage 7.53 then 3.20, stray 22.8 then 29.3 (22.8); r_spawn_foliage_far 6.22 then 3.64, stray 280 then 326.6 (280); r_int_house_b2/b4/b5/b6
15.71, 10.65, 6.74, 6.21 then 5.85, 6.68, 5.71, 4.54 (limits 2.6, 5.96, 3.42, 3.18). No limit was changed or raised, and `[limits.r_spawn_foliage]` stays
provisional: the thin-line score rose where the stock stipples the edge of the fade (D052) and ours blends. The tree branch outlines are the extra
`extra-tree-branch-outlines` (Q215), off in every profile.

### Ours before the tree fade against the stock, and which profile gets which (2026-11-08)

Policy (owner, 2026-11-08): `faithful` and `faithful-cosmetic` reproduce the stock, `clean` keeps ours as it was. The switch is `quirk-tree-fade` (Q216; `RenderRules::trees_fade_near_player`): on in the two faithful profiles, off in `clean`, where the code path of the earlier picture is the plain one (every tree drawn whole, in the ordinary pass, no outline). The branch outline is the extra `extra-tree-branch-outlines` (Q215), off everywhere.

| Situation (measured) | Stock | Ours before (now `clean`) | Ours now (faithful profiles) |
|---|---|---|---|
| ordinary tree east and south, near (`r_tf_ord` 28 places) | alpha 0.05 over the whole picture, leaf outline | whole | as the stock, error one square at the edge of the reach |
| ordinary tree west or north (36 places) | whole | whole | whole |
| tall tree inside the zone round the player (27 places) | crown above 220 units cut (alpha 0), foot whole (west, north) or 0.05 (east, south) | whole | cut; the foot of ours keeps the base sprite's lowest rows, the stock draws a stump piece |
| tall tree east and south, far (`r_ero_b`, `r_ero_c`, `foliage-spawn-far`, `r_roof_z1`) | faded in the upper-left part of the crown | whole | faded inside a ground-square limit (7.5 east, 7.5 south), good to about two squares |
| leaf layer and bare branches of a faded tree | outline on the leaves only | no outline | same; the branches outlined only with Q215 |
| soft edge of the fade | random dither | none | smooth blend (D052) |
| what lies behind a faded tree | shows through | covered | shows through (a faded tree is in the late pass and writes no depth) |
| tree 16 east, 2 north at zoom 1.5 (`r_zoom z150`, `r_cam zoom150`) | nothing of its edge at the picture's edge, whole at 1.75 and over | whole | whole: differs (open) |
| trees 15 and more squares west or north in the interior shots (`r_int_house_b2`, `b4`) | not drawn at all | whole | whole: differs (open) |
| time of the fade | not measured (a placed tree was at its alpha in the first picture, 2 frames later) | none | none: the picture is the settled one |

The live client's symptoms of the owner (2026-11-08, three screenshots of the street with the mailbox): the top half of an ordinary tree is missing; a crown is gone and only outline strokes stay; the trees are whole again a few steps later; the transition is reported broken, its nature not yet measured. Those came from the far-fade rule (a partly faded ordinary tree) before the last change of this entry; since then an ordinary tree fades whole or not at all in the code, which has not been checked in the live client.

### The tree fade rebuilt from spec/render/tree-fade.md (2026-11-08, later)

The fitted build above is replaced: the stock's own see-through picture (read from the install), the memoryless flag, the screen box, the per-tree numbers with the clock, the crown cut of tall trees as crown piece and stump picture. `clean` differs only in the crown cut (switch `quirk-tree-crown-cut`, Q265, off there) and in the optional branch outlines (Q215); the earlier fitted ellipse, near and far rules and the 512-unit tall test are gone. The side margin of TF2 is fitted (128 units, 70 to 255 measured) against the spec's source-only 384.

`render_scene`, shots that carry trees, rmse percent (limit): `r_roof_z1` 5.83 then 1.26, ssim and changed pass, and its stray score passes; `r_ero_b` 11.18 then 1.98 (2.88) and its stray score passes (14.1 before this rebuild, over 13.1); `r_ero_c` 5.07 then 2.48 (4.09); `r_doorway` 4.08 then 4.01 (4.02); `r_spawn_foliage` 7.53 then 2.85, stray 29.3 (limit 22.8, still over); `r_spawn_foliage_far` 6.22 then 2.96, stray 328.8 (280, still over); `r_int_house_b2` 15.71, b4 10.65, b5 6.74, b6 6.21 all pass now; `r_zoom` z150 and `r_cam` zoom150 pass now. Still failing of the 20 listed on 2026-11-08: `r_zoom z175_wall` (stray 222.4 against 221.4) and `r_cam zoom175` (200.7 against 199.7), both one over, unchanged by the trees; `r_int_office` partly_covered_px 14 against 6 (unchanged). Failures that are not the trees' (no tree in the picture or another agent's change): `r_int_house_b3` 6.91 against 6.9 and `r_int_items_b3` ssim 0.8649 against 0.865 (no tree in either), the `furniture_order` rows of `r_int_house_b3`, `r_int_items_b3` and `r_roof_z1`, and `patch/r_roof_z1/gate_from_model`. Still ours: `r_spawn_foliage` and `_far` stray scores, `clock90:r_ero_b` stray 17.36 against 16.3, `furniture_order/r_spawn_foliage` 146 against 60.

## Light and the seen squares (2026-11-11, implementer)

The renderer now lights the world: the squares the player has not seen are black, the seen ones carry the sky light and the light that flows into buildings
(`pz-light`, `spec/render/lighting-*.md`, `vision-darkening.md`). **Owner bar (2026-11-11): the light is to match the stock frame to renderer noise, nothing else
allowed. No limit was loosened for this change; the rows that fail stay failing and are listed below with their cause.** The scenes differ in how it shows.

**Scenes with the lighting switched off** (the debug option in the scene file: most of them) are drawn at full light as before. What changed for them is only the
glow of a lit lamp (Li7, LS-S6): it is drawn when the lamp's square has been seen, which is now worked out as the stock does (line of sight and the cone, the squares just
ahead of the player, and for a scene with `look_around` the four turns north, east, south and west first) and no longer as a cone and a circle without walls. Rows that
now fail because of it (listed, not raised): `max_lamp_glow_under_roof_px` 1 against 0 for `r_zoom` (z200, z250), `r_cam` (zoom 200, 250) and `r_gate_iso_z2` (17 shots: a
lamp that is now seen by line of sight leaves one pixel of its glow under a roof's faint edge pixel); `r_co_fade_bed` rmse 2.52 (2.41), ssim 0.9797 (0.98), changed
2.98 (2.94); `r_gate_map_10624_9390` changed 46.05 (46.02).

**Scenes with the lighting on** (`r_light_dark`, `r_light_E`, `r_light_N`, `r_light_W`, `r_light_dusk`, `r_light_dusk2`, `r_light_night`, `r_light_night2`, `r_indoor`,
`r_co_night_a1`). The seen squares now come from the vision rules, so the black region has the stock's shape and a soft edge. RMSE against the stock fell for all but
two: r_light_dark 20.92 to 8.11, r_light_E 20.50 to 10.29, r_light_N 18.26 to 12.92, r_light_W 17.00 to 12.42, r_light_dusk2 and r_light_night2 20.9 to 8.10, r_light_night
20.65 to 13.80, r_indoor 19.09 to 9.63 (SSIM 0.61 to 0.69 before, 0.80 to 0.87 now); their `max_rmse_percent` and `min_ssim` are tightened to the new measurements. Worse:
`r_light_dusk` (16.12 to 19.68) and `r_co_night_a1` (31.62 to 46.68). Rows that fail now (listed, not raised): the stray score of the nine scenes (r_light_dark 22.8
against 7.6, r_light_E 40.2 against 6.6, r_light_N 15.2 against 13.1, r_light_W 13.0 against 8.7, r_light_dusk 15.2 against 0, r_light_night 16.3 against 1.1, r_light_dusk2 23.9 and
r_light_night2 22.8 against 7.6, r_indoor 54.3 against 14.2), the partly covered pixels of r_light_E (558 against 550), r_light_N (569 against 568), r_light_W (570 against
561) and r_indoor (7 against 6), and `r_co_night_a1` (rmse 46.68 against 31.63, ssim 0.156 against 0.482, changed 92.6 against 51.9). Causes: a few thin pixels along the edge of
the seen region where the stock's soft edge has none (19 of 921,600 pixels in r_light_dark); the vision polygon (VD7) is not built, and it darkens the stock's picture by about
7.8 percent outside the cone and behind walls (measured: where both pictures are lit, the median pixel ratio ours/stock is 1.0009 in r_light_dark, and 1.078, 1.088 and 1.121
over the grass ahead, the grass to the right and the fence area that lie in the polygon's shadow); the sources (lamps, room lights) are not built (the wall by the lamp
reads 0.938); and the old goldens remember (below).

**Measured against the stock at the bar's metric** (mean absolute error per channel, the share of pixels differing by more than 2 levels, the 99th percentile of the largest
channel error, over the pixels lit in both pictures):

| Where | Pixels | MAE R / G / B | > 2 levels | p99 |
|---|---|---|---|---|
| empty field, lighting off in both (the renderer's noise, `r_lt_field_off`, run `lt-e6`, the region ahead of the player) | 67,200 | 0.75 / 0.75 / 0.68 | 11.6 % | 5 |
| empty field, light on, 87 states of the ground sweep (`r_lt_sweep`, run `lt-e8`), the same region: mean / worst phase | 67,200 each | 0.81 / 0.78 / 0.69 mean; 1.88 / 1.79 / 1.58 worst | 10.1 % mean; 25.2 % worst | 10.8 mean; 13 worst |
| the same 87 states: mean brightness ratio ours / stock | | 1.002 to 1.030 | | |
| objects on the field (`r_lt_obj_on`, ground 76 to 249), region ahead of the player | 66,700 to 67,200 | 2.6 to 6.2 / 2.3 to 5.4 / 3.2 to 8.8 | 29 to 51 % | 23 to 91 |
| `r_light_dark` (fresh-light-dark), both lit | 475,000 | 5.60 / 5.39 / 3.87 | 46.3 % | 64 |
| `r_light_E` / `r_light_N` / `r_light_W` | 460,000 / 660,000 / 650,000 | 7.86 / 7.47 / 6.05, 8.43 / 8.16 / 6.90, 7.61 / 7.48 / 5.78 | 51.7, 46.9, 42.2 % | 96, 95, 96 |
| `r_indoor` (fresh-indoor) | 483,000 | 16.17 / 13.03 / 16.30 | 99.4 % | 81 |

The open ground at the 87 light levels is at the renderer's noise (MAE 0.8 against the floor 0.75, a few phases to 1.9, ours up to 3 percent brighter in the mean:
open). Everything with objects, walls, a cone edge, a lamp or an interior is not at the bar: the polygon, the sources, the objects scene's own differences (`r_lt_obj_off`,
lighting off in both, already has MAE 6.6 and p99 89 there) and the history of the goldens account for the gap; none of it is yet separated per region.

**The old goldens remember.** The `lt-*` runs and the older `rend-g*`, `co-g1` runs were taken in one session at one place, so a square seen in an earlier scene stays lit in a
later picture; our harness starts each shot in a fresh world (`SeenBefore::Nothing`, plus the scene's `look_around`). The fresh-state run of `r_light_dark` has 39.2 percent
black pixels against our 47.1 (8.8 percent of the pixels lit in the stock and dark in ours, 1.0 the other way); adding a turn east before the shot covers the stock's lit region
(0.6 percent missing) but lights 6.7 percent that the stock keeps dark, so the stock's history before the shot is not one turn. The stock's `can-see` flags themselves match our
cone (the probe's open field facing east: every square beyond the near circle and within 60 degrees of the facing is can-see, 6 of 14 in the 70 to 80 degree bin, none beyond 80); what differs is the seen memory. Question
`render.lighting.oldgoldens.001` in `spec/QUESTIONS.md`; the remedy is new stock captures in fresh worlds with the seen flags in the listing.

`compare.py` printed only the first twenty failures; it prints all of them now.

## Light round 2 (2026-11-11, later: stock seen flags, the vision polygon, the floor shading)

**Owner bar and how it is checked now.** `python3 tools/parity/render_scene/lit_metrics.py --engine DIR --golden RUN [--classes DIR]` prints, per shot, mean absolute error per channel, the
share of pixels more than 2 levels off and the 99th percentile of the largest channel error over the pixels lit in either picture, and the same per region (floor, wall, object, tree, ground
cover, lamp glow, sprite edges); `vanilla_offscreen --classes` writes the class picture (`<shot>.classes.png`, the kind of sprite drawn at each pixel, depth and alpha decide) and the light of
every floor tile (`<shot>.floors.json`). The limits of the lit scenes in `scenario.toml` are set at the stock's own noise (`max_rmse_percent` 1.5, `min_ssim` 0.985, `max_changed_percent` 3.0) and
are **not** loosened to fit our output; they fail until the sources, the wall colours and the interiors are done (below).

**Stock seen flags (render.lighting.oldgoldens.001).** The sidecar of every stock shot lists, for the squares within `vis.radius`, the game's own seen flag (bit 8). `vanilla_offscreen --stock-seen RUN`
(repeatable) starts the picture's memory from those flags for the squares listed and from the vision rules for the rest. Radius 14 covers a 1280 by 720 picture at zoom 1, so the scenes of the
lighting round list 14 (`r_light_dusk`, `_night`, `_dusk2`, `_night2`, `r_indoor`, `r_lt_obj_*`, `r_lt_field_off`; `r_co_night_a1` already did). New fresh-world captures (silenced, scratch profiles,
client lock): `lt2-night` (the four dusk and night scenes, one world, the flags are listed per shot), `lt2-indoor`, `lt2-co-night`, `lt2-obj` (`r_lt_obj_on` five phases, `r_lt_obj_off`,
`r_lt_field_off`), `lt2-nl` (the lit scenes with lighting and polygon off), `cw1` (four scenes outside the window of house_a; its check `r_cutwin_e:camera_still` failed, the run is in
`.local/golden/screens/discarded/cw1`). **Old goldens replaced as references**: `rend-g3` (`r_light_dusk`, `r_light_night`) and `rend-g5` (`r_light_dusk2`, `r_light_night2`) by `lt2-night`; `fresh-indoor`
(`r_indoor`) by `lt2-indoor`; `co-g1` (`r_co_night_a1`) by `lt2-co-night`; reason: their listings had radius 8 or none and the runs shared one session's memory. `lt-e6`/`lt-e8` stay for the
sweep (its memory is the same as `lt2-obj`'s, same place and `look_around`). **Finding**: the `hour` 19 and 0 scenes and their `climate` overrides draw the same noon picture in the stock (mean luma
52.0 in all four, daylight 0.84 at hour 0): they are not night scenes; darkness is covered by `r_lt_sweep` and `r_lt_obj_on`.

**Another finding: stale chunks.** A stock picture taken with the lighting switched off, after lit phases in the same world, keeps the lit pictures of the chunks away from the player (about 2.8
percent darker, the last phase's ground 249 of 255, outside a rhombus of chunks round him; with the lighting off and the squares black or lit as its seen flags do not say, `lt2-nl`). So a
lighting-off stock picture is comparable only near the player; the renderer's noise floor below is taken over the cells where the two pictures are the same chunk picture.

**Renderer noise floor** (`r_lt_field_off` and `r_lt_obj_off` of `lt2-obj`, lighting and polygon off in both, 40 by 30 pixel cells whose pictures are not stale, 430,000 and 385,000 pixels): floor
0.18 / 0.18 / 0.16, 2.3 percent over 2 levels, p99 5; objects 0.16 / 0.14 / 0.08, 0.0 percent, p99 1 (obj scene 0.29 / 0.24 / 0.26, 1.0 percent, p99 2); sprite edges 2.3 / 2.1 / 1.7, 26.8
percent, p99 32; the whole 0.26 / 0.24 / 0.20, 2.7 percent, p99 5. (The cells are chosen by their own small difference: the floor is a lower bound of the noise.)

**What was built (Track P for the polygon)**: the vision polygon (D190, D191; `crates/plugins/runtime/renderer/shared/src/logic/lighting/ported/`, shader `vision_shadow.wesl`): hard edge, floors of
the player's level only, 0.934 before the final pass, 93 percent of the shadowed floor pixels of the stock picture `r_lg_vp room` agree. The floor shading split (D155): the stock shades a floor
tile's four colours as two triangles cut from the left corner to the right one. Both measured on `r_light_dark`, stock seen flags as the memory:

| `r_light_dark`, region (pixels) | before this round (round 1 model memory, no polygon, top-bottom split) | now | the noise floor |
|---|---|---|---|
| lit in both (550,000) | 5.60 / 5.39 / 3.87, 46.3 %, p99 64 | 1.64 / 1.52 / 2.10, 12.8 %, p99 32 | 0.26 / 0.24 / 0.20, 2.7 %, p99 5 |
| floor (444,000) | not split | 0.85 / 0.76 / 1.50, 7.7 %, p99 12 | 0.18 / 0.18 / 0.16, 2.3 %, p99 5 |
| wall (23,000) | not split | 10.0 / 9.5 / 9.1, 40.6 %, p99 80 | not measured (no wall in the lighting-off scenes) |
| object (15,000) | not split | 1.84 / 1.64 / 1.82, 9.8 %, p99 45 | 0.16 / 0.14 / 0.08, 0.0 %, p99 1 |
| sprite edges (71,000) | not split | 3.76 / 3.60 / 3.60, 35.8 %, p99 47 | 2.3 / 2.1 / 1.7, 26.8 %, p99 32 |

The same for the other scenes (lit in both): `r_light_E` 2.04 / 1.93 / 2.80, 17.8 %, p99 40; `r_light_N` 1.77 / 1.67 / 2.67, 18.1 %, p99 30; `r_light_W` 1.56 / 1.45 / 2.28, 15.1 %, p99 29; `r_indoor`
6.17 / 6.01 / 6.04, 37.2 %, p99 72 (floor 2.17, wall 6.4, object 10.1 with ours 3.7 brighter); `r_co_night_a1` 6.74 / 6.64 / 6.42, 42.6 %, p99 35 (object 11.9, ours 10 brighter);
`r_light_dusk` and `_night` as `r_light_dark` (the stock's picture is the same noon). **None of these is at the bar yet.** Causes by region: floor, a blue deficit of 0.9 percent in
lit pictures that the lighting-off pictures do not have (open), the polygon border (a 1 to 2 pixel line, a shift of the mask by half a texel changes nothing), the one-square ramp of the edge fractions
(D154), the lamp spill on the lit squares at the lower right (sources); wall, the stock lights wall pieces beside unseen squares (a drain pipe, a door frame) that ours draws black: its upper vertex
colours are not the floor vertices (every wall with the upper corners at the sky made the wall region worse, 15.6; the rule is between); object, ours about 1 level darker; interiors, the
room lights and lamps (task 5) and the objects' brightness; sprite edges, our raster against the stock's.

**The 36 failures of round 1** (`.local/parity-runner/new/logs/render_scene.log`, the run of this round, before the new limits): unchanged in count. 24 are `max_lamp_glow_under_roof_px` 1 against 0
(`r_zoom` z200 and z250, `r_cam` zoom 200 and 250, `r_gate_iso_z2` seventeen shots): a lamp seen by line of sight leaves one pixel of its glow where a roof's faint edge pixel is; cause named
(the glow's depth ordering against the roof's edge pixel; the stock draws no glow under a roof), not fixed this round. The stray score and partly covered pixels of the lit scenes, the `r_co_fade_bed`
and `r_gate_map_10624_9390` fractions, `r_co_night_a1` and the rest: listed, not raised.

## Light round 3 (2026-11-11, later: ForceAmbient roofs, lamps and room lights, the per-square check)

**New harness inputs** (`vanilla_offscreen`): `--stock-climate RUN` takes the ambient, night, daylight, desaturation and global light colour of the stock sidecar's `projection.camera` as the picture's climate (the roofs' grey and the sky are then the stock picture's, whatever its weather was);
`--stock-lights RUN` takes the stock's `visibility.lights` list (each switch's `activated`) as the states of the switches and counts the room switches it does not list as off (the stock's room roll is unseeded and cannot be reproduced); `square_lights.py OURS_DIR GOLDEN_RUN [--vertices] [-v]` counts the differing squares or vertices. `--classes` also writes `<shot>.lights.json`, the colour of
every square of every level the light grids hold (`[x, y, level, r, g, b]`). The check that makes the grid exact or not independent of the picture: our square colours against the stock sidecar's own `squares` r, g, b (a stock value is a float with four decimals, round it times 255):
`r_indoor` 911 squares on levels 0 and 1, 99.8 percent exact; `r_co_night_a1` 879, 100 percent; `r_light_dark` 739, 100 percent; `r_lt_switch` (20 states of the doorway house at night, run `lt-e8`, 346 squares each) `asis` 84.7 percent exact, mean error 6.4 levels (it was 40 before lamps and rooms).

**What the numbers said.** The square grid was already right at noon (the sky is 255 outdoors, the flow indoors); the 5 to 10 level error of the interiors was the roofs: the tiles with the property `ForceAmbient` are drawn with the sky's ambient, not their square's light (`lighting-draw.md` LD6),
and the level above the player needs no seen rule of its own (the stock lists 0 for its unseen squares): deviation D152 is removed. The owner's metric, lit in both, stock seen flags, stock climate and switch states:

| scene | before this round | now | floor | wall | object | edges |
|---|---|---|---|---|---|---|
| `r_indoor` | 6.17 / 6.01 / 6.04, 37.2 %, p99 72 | 4.26 / 4.19 / 4.23, 29.7 %, p99 72 | 2.17 / 2.25 / 2.33 | 6.42 / 6.33 / 6.56 | 4.25 / 4.03 / 4.02 (was 10.1) | 7.8 / 7.7 / 7.2 |
| `r_co_night_a1` | 6.74 / 6.64 / 6.42, 42.6 %, p99 35 | 3.05 / 3.06 / 2.84, 25.4 %, p99 31 | 1.45 / 1.24 / 0.99 | 4.35 / 4.29 / 3.96 | 1.66 / 1.94 / 1.98 (was 11.9) | 6.9 / 6.8 / 6.1 |
| `r_light_dark` | 1.64 / 1.52 / 2.10, 12.8 %, p99 32 | unchanged | 0.85 / 0.76 / 1.50 | 10.0 / 9.5 / 9.1 | 1.84 / 1.64 / 1.82 | 3.8 / 3.6 / 3.6 |

Noise floor (round 2): floor 0.18 / 0.18 / 0.16, objects 0.16 / 0.14 / 0.08, edges 2.3 / 2.1 / 1.7. **Nothing is at the bar yet.** Causes left: wall pieces (a pole or door frame on a square beside unseen ones is lit by the stock at 0.42 where ours is black: its vertex colours are neither the
floor vertices nor the plain largest of the four squares round a corner, which made it worse, 16.3 against 10.0 in `r_light_dark`); the blue deficit of 0.8 percent in lit floors (only in lit pictures: not the sky light, whose blue is 255); the room light's spill off the straight line; the room states
beyond the stock's list; `r_indoor` objects 2 levels dark on average in the room (cells at the doors and windows, which the stock draws lighter: not lighting); the clock hands and the switch's pip.

## Light round 4 (2026-11-11, later: wall pieces, the level above, the polygon in the window, the lamps' cache, the room switch picture)

**New inputs.** `vanilla_offscreen --stock-vertices RUN` takes the eight vertex colours of the squares a stock run lists (the scene option `vis.verts` makes the stock mod list them: `tools/oracle_mod/.../PzrScreens.lua`, `tools/oracle/screens.py`, runs `lt4-*` and `lt4z-*`) in place of ours, which separates the draw of a wall from the rule that makes
its vertex colours. `python3 tools/parity/render_scene/upper_level_objects.py` draws the street lamp and power pole scene `r_lt_pole` (stock run `lt4-pole`) from the stock's flags of level 0 only and compares the pole's upper part, which stands on a square of level 1, with the stock's picture.

**Walls (the biggest region).** Three causes, each found by looking at the stock's pictures and confirmed by the metric: (1) **a corner piece (both walls) is two halves**, not one nudged quad: the west half runs from floor vertex 3 to 0, the north half from 0 to 1, upper vertices 7, 4, 5, no nudge (`lighting-draw.md` LD2); the lit end fades to the corner and the other half is black beside a dark room where our single quad lit it through the corner (the shader reads six colours: `sprite_light.wesl`, `vertices.rs`);
(2) **door frames and the south-east corner post are lit as wall pieces** (the post as a west wall) where we lit them with their square's colour (black beside unseen squares: the "pole" and "door frame" of round 3); the door leaf and the window object stay square-coloured, which the stock's pictures say (the source reads otherwise: LD17); (3) the nudge of two corners is in the stock's pictures (wall error 1.51 with, 2.79 without it in `r_co_night_a1`: LD-Q1 answered).
Left (the vertex colours at the top of a wall beside walls are not always the floor's: LD18, QUESTIONS `render.lighting.vertices.upper.001`): with the stock's own vertices fed in, the wall region of `r_indoor` falls from 8.1 to 4.8 against `lt4-indoor`, so about 3 levels of the interiors' wall error are this rule.

**The level above the player.** The stock lists the squares of level 1 above a seen street as seen and lit and an object that stands on one (the head of a street lamp, a power pole's upper part) is lit by it; ours listed them unseen (0) and drew the top of the pole black with a hard edge where level 1 starts (the owner's report: poles and power lines blacked out). Rule D215: a square with no floor of its own counts as seen for the light when the square under it has been seen (924 of 1,003 squares of level 1 agree
with the stock's flags in five scenes; the rest are roofs, which `ForceAmbient` lights). The pole's upper part against the stock: mean absolute error 10.7 / 10.2 / 11.8 before, 0.84 / 0.28 / 2.28 after (`upper_level_objects.py`; stock `lt4-pole`, picture `r_lt_pole`, pole at the right edge). The lamp head and the lower pole were already lit.

**The pole's head on level 2 (audit of 2026-11-11; `lighting-grid.md` LG14; stock run `lt5-pole3`, scenes `r_lt_pole3`, `r_lt_pole3n`, `r_lt_pole4`).** The owner's report: the cross-arm, the insulators and the head of a wooden power pole black with a hard edge where level 2 starts. The rule of one level (D215) lit level 1 and left level 2 black; the pole at (10679, 9381) has its head and its wires on level 2. The stock's flags of that column are the ground's at every level (16 of 16 listings; 503 of 509 wire squares of level 2 seen over seen ground; colour equal in 464 of 464). `upper_level_objects.py` now has four cases (`lamp`, `pole`, `pole_behind`, `pole_holdout`; `--case NAME`): ours drawn from the stock's level 0 flags only against ours drawn from every flag the stock lists, over the head and the wires (the share of pixels that differ must be at most 0.5 percent; ours against the stock's own picture is printed beside it: 2 to 7 levels, the noise of the drawing), and `--flags` (the chain rule on the stock's own listings, no picture). On the build of 17:51 (the memory of the level above and below, `vision.md` V35) `lamp` passes and the three pole cases fail (head 1.6, 2.7 and 1.5 percent, wires 0.7, 1.0 and 0.7): the wires over squares that the player's sight on level 1 does not reach stay black (the pole_behind wires, south of the pole with the player facing north, are flagged seen by the stock at all three levels). A stock capture of the owner's place takes about three minutes: `python3 tools/oracle/screens.py --accept-tos --scene r_lt_pole3 --scene r_lt_pole3n --scene r_lt_pole4 --size 1280x1000 --run-id NAME` (the head is about 500 pixels of picture above the foot, so the size 1280x720 cuts it off).

**The metric table** (`lit_metrics.py`, lit in both, stock seen flags, climate and switch states; noise floor of round 2: floor 0.18 / 0.18 / 0.16, objects 0.16 / 0.14 / 0.08, edges 2.3 / 2.1 / 1.7):

| scene | round 3 | now | floor | wall | object | edges |
|---|---|---|---|---|---|---|
| `r_indoor` | 4.26 / 4.19 / 4.23, 29.7 %, p99 72 | 3.92 / 3.86 / 3.93, 27.8 %, p99 67 | 2.17 / 2.25 / 2.33 to 2.18 / 2.26 / 2.34 | 6.42 / 6.33 / 6.56 to 6.02 / 5.95 / 6.23 | 4.25 / 4.03 / 4.02 to 3.44 / 3.23 / 3.24 | 7.8 to 7.4 |
| `r_co_night_a1` | 3.05 / 3.06 / 2.84, 25.4 %, p99 31 | 1.72 / 1.72 / 1.80, 15.4 %, p99 29 | 1.45 / 1.24 / 0.99 to 1.48 / 1.27 / 1.01 | 4.35 / 4.29 / 3.96 to 1.51 / 1.39 / 1.91 | 1.66 / 1.94 / 1.98 to 1.33 / 1.60 / 1.64 | 6.9 to 4.0 |
| `r_light_dark` | 1.64 / 1.52 / 2.10, 12.8 %, p99 32 | 1.40 / 1.30 / 1.89, 12.1 %, p99 23 | 0.85 / 0.76 / 1.50 to 0.88 / 0.80 / 1.52 | 10.0 / 9.5 / 9.1 to 3.39 / 3.05 / 3.21 | 1.84 / 1.64 / 1.82 (same) | 3.8 to 4.0 |

**No scene is at the bar.** The regions above the noise floor and their causes: walls (the upper vertices, LD18, 3 levels in the interiors; the lines of stock walls the cut-away draws differently in `r_indoor`, not lighting); the blue deficit of 0.8 percent in lit floors (in `r_light_dark` ours/stock is 0.998 / 0.996 / 0.991 on the floor near the player and 1.032 / 1.032 / 1.027 in the lighting-off picture: the blue is lower relative to red in both, more in the lit one, cause not found: the light is 255 in both); floor 2.2 in `r_indoor` (the one-square ramp of the edge fractions D154 and the room light's spill D211); objects (our raster; `r_indoor` the doors and windows, not lighting);
sprite edges (our raster); the polygon border.

**The failure list**: 55 distinct lines before and after, the same ones, none new (the list did not shrink; the numbers of the lit scenes did: `r_light_dark` rmse 2.39 to 1.72, `r_indoor` 4.84 to 4.70, limit 1.5). A build with the old wall rules, run to find out whether the new rules added any, had 74 lines: the 19 extra were the lit scenes' rmse and ssim rows and the `furniture_order` rows that the corner rule removed. The five small round 3 regressions stay (`r_indoor_fullvis`, `r_int_office` partly covered 14 against 6, `r_gate_map_10624_9390`, `r_gate_map_10717_9569`): the stock draws the room switch's picture for exactly the switch we now draw (`int-g1` lists one switch shown, seen, off: LS-S6, `render.lighting.switch.010`, 4,482 listed switches agree with the rule), so these 14 pixels are the stock's too; their limits stay as they were (not loosened). The 24 `max_lamp_glow_under_roof_px` rows: the glow
pixel lies under a roof tile's edge pixel of alpha 1/255, which the check counts as covering and a blend does not hide; the stock draws that pixel the same way (its alpha test passes any alpha above 0); the pictures of those scenes carry no listing to compare with, so the rows stay.

**Costs** (`light_bench`, quiet machine): recompute standing 0.70 ms (round 2: 0.78, round 3: 1.1), walking 1.05 ms, frame work at lightFPS 15 5.99 to 6.09 ms (limit 6.15). The cache of the lamps' light per level (D212) and the quick vertex rule (D212, equal to the plain rule on 200 random blocks) did it.

## Floor items (S3.6, 2026-11-15)

The renderer draws the items lying on the squares (spec `spec/render/items-on-surfaces.md`): the model of the item's type, placed at (x + xoff, y + yoff, z + zoff), turned by the
item's turn, after the square's objects, in the late pass of its square. The 276-picture baseline above draws none: its scenes list no items and the offscreen example adds
none unless it is asked.

```
engine:  cargo run -p pz-render-vanilla --release --example vanilla_offscreen -- --profile faithful --seed pzr --scene r_item_paperwork --scene r_item_control \
           --out OUT --run-id items --door-states-dir {engine_out}/door_states/main
         ... --scene r_int_items_office --stock-items .local/golden/screens/int-g4 ...     # the items a golden run listed in the scene's sidecar
compare: python3 tools/parity/render_scene/item_boxes.py --golden items-g2 --ours OUT --ours-without OUT_WITHOUT SCENE...
scenes:  python3 tools/oracle/screen_scenes/make_item_scenes.py    # r_item_*: 16 items of one type, turned 0 to 315, floor row and raised row (runs items-g2, int-g4)
```

`--stock-items DIR` (repeatable) replaces the items of a scene by those the sidecar `DIR/<scene>.json` lists (`WorldInventoryItem#it=..;wx=..;wy=..;wz=..;rot=..`, `rot` since the
mod of 2026-11-15): the items of a stock world are random per run (I6), so a scene is compared with the items of the run it is compared against. The scene files of `r_item_*` carry
their items and their turns (`"arg": "Base.Axe@0.5,0.5,0.302,45"`: place, height, turn).

`item_boxes.py` cuts the 40 by 30 pixel box round each item's I2 point out of the stock picture and of ours and prints the share of its pixels whose luma (3 by 3 blur) differs by more
than 16 of 255. The spec's "at most 4 percent changed in the item boxes" is **not met by this measure and cannot be**: the boxes of a scene that draws no item already differ by 3 to 48 percent
(the lighting of the ground and tables, the seen squares), so the number that shows the items is the share with them against the share without them.

## Garage lighting round (2026-11-15)

```
engine:  vanilla_offscreen --profile faithful --seed pzr --classes --scene r_gar_a_n_d1 \
           --stock-seen .local/golden/screens/gar-2 --stock-climate .local/golden/screens/gar-2 \
           --stock-lights .local/golden/screens/gar-2 --stock-curtains .local/golden/screens/gar-2 --out OUT
```

`--stock-curtains DIR` (repeatable) draws the curtains the sidecar `DIR/<scene>.json` lists as shut (`...curtains_02_25:1.000:1.000#op=0` in the squares' objects): a stock world starts with
about 6 percent of its curtains shut (QUESTIONS `render.curtains.start.001`) and the map holds every curtain open, so a scene is compared with the curtain states of the run it is compared
against. The shut picture replaces the curtain object's sprite in the world (`draw_curtains_shut`), which makes it shut for sight and light; the curtains of the shot before are shown as the
map has them first. The listing of a run that holds shots with different curtain states (`lt-e8`) is read shot by shot.

`--classes` also writes `<shot>.lights.json` (`[x, y, level, red, green, blue]` per square) and `<shot>.vertices.json` (`[x, y, level, [4 floor vertex colours], [4 upper vertex colours]]`). Against
the stock's `visibility.squares` (colour and the eight vertex colours of each listed square) they say which squares and vertices are wrong, which the pictures cannot: squares more than 6 of 255 off, over
`gar-2` (10 shots, 8,723 squares) 261 before, 207 after; over `lt-e8` (177 shots, 53,329 squares) 3,989 before, 2,689 after (D720, D721).


## Garage gate (2026-11-15)

`python3 tools/parity/render_scene/garage_gate.py OURS_DIR [--base BASE_DIR]` compares the cut flags and the picture RMSE of the garage, gate and storage-unit
scenes (`GARAGE_SCENES` in the script) with the stock's runs `gar-1`, `gar-2`, `gates-2` and `cut-store`, and with a folder from a build before a change: a scene
fails when its flag differences or its RMSE grow. The docstring has the two `vanilla_offscreen` calls that make `OURS_DIR` (the `gar-2` scenes take the stock's
seen squares, climate, lights and shut curtains as inputs). Known open differences are in `LIMITS` (QUESTIONS "Garage doors").
