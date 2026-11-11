# Harness ui_draw

Interface step U2: the drawing of the interface, headless. Spec: `spec/ui/drawing.md` (D1 to D34), `spec/ui/render-stage.md` (G6 to G9, G12),
`spec/ui/scaling.md` (S1), `spec/ui/textures.md` (X9), `spec/ui/fonts-and-text.md` (F7 to F13). Plan: `docs/plans/agent-queue.md`, "User interface".

```
python3 tools/parity.py run ui_draw
cargo run -p pz-client --release --example ui_draw_probe -- --out /tmp/ui_draw --menu-frames 360 --background stock    # the probes, their pictures and the menu
cargo run -p pz-client --release --example ui_draw_probe -- --out /tmp/ui_menu_1080 --size 1920x1080 --scripts none --menu-frames 360 --background stock
python3 tests/oracle/ui/check_B.py /tmp/ui_draw                                                            # the checker on the engine's rows and pictures
python3 tools/parity/ui_draw/compare.py --engine /tmp/ui_draw --engine-1080 /tmp/ui_menu_1080
python3 tools/parity/ui_draw/compare.py --self-test
```

## Engine side

`ui_draw_probe` (an example of `pz-client`) boots the client role of the Lua host to the main menu, runs the oracle's drawing probes
(`tests/oracle/ui/probes/B_*.lua` and `A_tree_clip.lua`, `A_tree_draw_geometry.lua`, the list `DRAW_SCRIPTS`) frame by frame with the runner
`tests/oracle/ui/engine_runner.lua`, and **paints every frame** with the interface painter (`pz-render-ui`, `UiScreen`): the clip a frame leaves on
outlives it (spec D30), so a probe that leaks a clip must see its effect in the frames after. A script's `P.shot(name)` takes the picture of that
frame (and waits three frames, as the stock's screenshot does) and writes `shots/<name>.png`. The rows go to `mod_output.jsonl` in the format of the
stock probe mod. With `--menu-frames N` it also writes the main menu after N frames, as `shots/main_menu.png` and, with `--background`, painted over the
stock's picture of its menu without the interface (`shots/main_menu_over_background.png`; `--background stock` takes the newest one of the stock's menu runs
of this size under `.local/ui`).

## Oracle side (recorded runs under `.local/ui`, never committed)

The newest stock probe run that holds each script or picture (`*-probes-*`), and the stock's menu runs `menu-<size>-*` (probe
`tests/oracle/ui/probes/B_menu_shot.lua`: the main menu, then the same frame with `MainScreen.instance` hidden, which leaves the engine's own background
alone). Taking them: `python3 tools/oracle/ui_oracle.py --accept-tos --label menu-1280x720 --size 1280x720 --script tests/oracle/ui/probes/B_menu_shot.lua`
(and `1920x1080`); it takes the client lock and starts the stock client silenced on a hidden display.

## What is compared

1. The verdict of every row of `check_B.py` that the engine run observes (PASS or FAIL) against the same row on the merged stock runs (34 rows observed,
   0 FAIL; the engine run of the 13 scripts judges the lines of D1 to D24, D30, D39, D41, G7, G9, F10 and F12), and the two element tree rows that need
   pictures (`ui.tree.clip.001`, `ui.tree.draw.002`: PARTIAL on both sides).
2. Every picture a script took against the stock's picture of the same name: RMSE at most 2.0 percent, changed pixels at most 0.2 percent, SSIM at
   least 0.998. Measured: 0 to 0.75 RMSE for 16 pictures (the rectangles, textures, fits, tiles, lines, polygons, the rotated texture, text, the nested,
   scrolled, suspended and leaking clips, the order of the roots and the stages), 1.9 for `stencil_scroll_a`. The four pictures that show the main menu behind a probe
   (`stencil_leak_repaired`, `draw_geometry_all`, `tree_clip_*`) differ by the stock's background video (D184) and are in `expected.txt` until the engine
   draws it.
3. The main menu at 1280 by 720 and at 1920 by 1080, painted over the stock's background, against the stock's picture: limits RMSE 2, changed 1, SSIM 0.96;
   measured 0.73 / 0.10 / 0.986 and 1.07 / 0.53 / 0.971 (step U3: the texts of the language, the logo's grey from the clock's multiplier). What is left is the
   stock's background video, which moves between the stock's two pictures; the interface layer is within 16 of 255 everywhere.

`expected.txt` lists what the harness cannot judge yet; a listed entry that matches the stock fails the run as stale, so the list can only shrink.
