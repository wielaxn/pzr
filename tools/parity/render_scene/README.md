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

Every shot of the goldens `rend-g1` to `rend-g5` is compared except: shots whose scene has zombies (7) or draws the player
(19), because characters are not drawn yet, and the three stale golden shots of `rend-g3` (see render_projection). That is
93 shots of 20 scenes. `imgdiff.compare` writes a report per shot under `.local/reports/imgdiff/render_scene/<run>_<shot>/`
(`report.html` with swipe, overlay, heatmap and the regions); open the ones you want to look at. Each shot must also have
sidecar positions equal to the stock's (0 px).

## Measured (2026-11-03, first run, `--report-only`)

RMSE is over the whole frame (percent of 255), SSIM is imgdiff's luma SSIM; ranges are over the shots of a scene.

| Scene (run) | Shots | RMSE | SSIM |
|---|---|---|---|
| r_roof_z1 (g3) | 1 | 9.45 | 0.766 |
| r_doorway (g3) | 1 | 10.93 | 0.746 |
| r_house_out (g3) | 1 | 12.75 | 0.658 |
| r_indoor_full, r_indoor_fullvis (g3) | 1 each | 16.88 | 0.657 |
| r_zoom (g1) | 18 | 12.49 to 21.93 | 0.412 to 0.553 |
| r_cam (g1) | 17 | 12.50 to 32.36 | 0.213 to 0.557 |
| r_sprites (g1) | 26 | 20.85 to 21.24 | 0.529 to 0.532 |
| r_light_dark, r_light_dusk2, r_light_night2 | 1 each | 21.4 | 0.486 |
| r_light_night, r_light_dusk, r_light_full, r_light_E, r_light_W, r_light_N (g3) | 1 each | 23.8 to 33.6 | 0.206 to 0.397 |
| r_order (g2, hidden player) | 10 | 31.64 to 31.97 | 0.088 to 0.229 |
| r_order_stack (g2) | 7 | 31.83 to 31.86 | 0.221 to 0.225 |
| r_indoor (g3) | 1 | 37.34 | 0.337 |

The spec's target (draw-order.md, Harness 3) is 4 percent mean absolute luma difference over the pixels no animation or UI
changes. The renderer is **far from it**, and the numbers say where: the shots the model fits best (a roof on level 1, a
doorway, the house from outside) are at 9 to 13 percent; the worst are shots dominated by things the renderer does not model.

## The limits and why

`scenario.toml` `[limits.<scene>]`: for each scene the largest measured RMSE plus 5 percent and the smallest SSIM minus 5
percent, set once from the table above. They guard against a change that makes any scene worse; they are not parity and must
not be raised to make a change pass. Lower them when the renderer improves.

## What accounts for the distance (so a reader does not hunt for a bug)

1. **History in the stock frames.** Squares the player never saw are black in the stock picture even with the lighting debug
   option on, and which squares those are depends on where the session looked before (the g1 and g2 frames show lit squares
   behind the player). We draw every square lit when lighting is off. With lighting on we use the cone of
   `spec/render/visibility.md` F1 in the open, with no gradient at its edge and no line-of-sight blocking.
2. **Roof fades in the stock frames.** In the g1, g2 and light scenes the house south of the player has no roof: the stock
   object listings of the same house (rend-g3 `r_house_out`) show its roof sprites at alpha 0.056 with target 1, left over from
   a player who started inside it. We draw the roof (alpha 1), which covers a quarter of those frames.
3. **Cutaway walls** of the player's room are not drawn (visibility.md B2, open question R-cutaway), so `r_indoor` shows
   walls where the stock shows the room.
4. **Characters, shadows, items** are not drawn (the shots that show them are left out), erosion replaces ground cover and
   bushes in the stock world (their sprite names differ from the map's), colours are not lit by the stock's ambient stage
   (spec R-colour: about 10 of 255 darker), and a few squares of the stock world (the wooden structure at 10694 to 10698,
   9378) are not in the map files at all.
