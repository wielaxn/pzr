# Harness render_projection

Exact-tier harness for the world-to-screen numbers of the vanilla renderer: ledger rows `render.projection.world.001`,
`render.projection.camera.001`, `render.projection.zoom.001` (spec `spec/render/projection.md`). It compares the sidecar
our offscreen render writes with the sidecar of the stock client (the screenshot oracle) for the same scene, shot by shot.

```
engine:  cargo run -p pz-render-vanilla --release --example vanilla_offscreen -- \
           --scene-list tools/parity/render_projection/scenes.txt --out .local/engine/render_projection --run-id render_projection
compare: python3 tools/parity/render_projection/compare.py [--show N] [--json OUT]
check:   python3 tools/parity/render_projection/compare.py --self-test
runner:  python3 tools/parity/parity.py ... / python3 tools/parity.py run render_projection
```

There is no `[oracle]` step: the goldens are the screenshot runs `rend-g1` to `rend-g5` under `.local/golden/screens/` (made by
`tools/oracle/screens.py`: 122 shots of 24 scenes), listed in `scenario.toml` and hashed as inputs. The scene files are the
committed `tools/oracle/screen_scenes/<name>.json`.

## What is compared (docs/dev/tool-formats.md section 1.3)

| Part | Rule |
|---|---|
| `scene` | the keys x, y, z, zoom, hour, weather, ui, player, facing, ox, oy, resolution, name, shot_name, objects, probes equal; `resolution`, `phase`, `zombies_in_world` equal |
| `game_time`, `zoom` | hour and zoom within 0.001, month and day equal |
| `projection.camera` | `offX offY` 0.05; `zoom hour px py pz` 0.001; `playerAlpha fog cloud precipitation wind` 0.01; the window numbers equal; `daylight night globalLight` within `climate_tolerance` (below) |
| `projection.points` | by (label, x, y, z): `iso_x iso_y` equal, `exact_x exact_y pixel_x pixel_y` within 0.05 (the target is 0, and 0 is what is measured) |
| `projection.fit` | per-square steps equal, offset within 0.05, `max_residual_px` below 0.5 on both sides |
| `checks` of our side | all ok; `objects_placed` and `objects_seen_by_client` may fail only when the sidecar's `unsupported` names the object kinds it does not draw (zombies, items) |

Not compared yet: `visibility` (the sidecar lists `vis` as unsupported; 35 of the shots carry a stock listing) and the
contents of `unsupported`, which the summary prints.

## Measured (2026-11-03)

119 shots compared, 0 with differences: the largest difference over every probed square of every shot is 0 in `exact_x`,
`exact_y`, `pixel_x` and `pixel_y` (nine zoom factors, six places inside the square, level 0 and level 1, 1280 by 720).

## Deferrals, each with its reason

- **Three stale golden shots** (`rend-g3/r_tree_aside`, `r_tree_behind`, `r_tree_far`): the scene files were edited after
  that run (the trees moved to the right place and were recorded again as `rend-g4`). `scenario.toml` `[compare] stale`
  names them; any other shot whose scene differs fails.
- **Climate numbers** (`daylight`, `night`, `globalLight`): the engine has no climate yet, so the sidecar writes a clear
  noon (or the scene's `climate` overrides). The stock runs differ from each other by 0.016 in `daylight` for the same
  scene and hour (0.8463 in rend-g2, 0.8626 in rend-g3), so the 0.01 of the format table cannot hold for any constant;
  `climate_tolerance = 0.02`. Closes with the climate crate.
