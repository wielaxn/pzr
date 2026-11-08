# Harness client_window

Exact-tier smoke test of the window client (roadmap steps 8.1 and 8.4, milestone M1 "Look"). It proves that what the
window shows is what the renderer made, and that the input layer reaches the camera.

```
engine:  python3 tools/parity/client_window/run_client.py [--out DIR] [--adapter-name TEXT] [--install DIR] [--cases a,b]
compare: python3 tools/parity/client_window/compare.py [--manifest FILE] [--allow-software]
check:   python3 tools/parity/client_window/compare.py --self-test
runner:  python3 tools/parity.py run client_window
```

## What it does

`run_client.py` builds `pz-client` and the offscreen example (release), starts a **private Xvfb** (nothing appears on any
desktop), and runs `pz-client` on it with the real GPU. Input is real X input sent with `xdotool` (XTEST), so the whole
path from the window library to the camera runs. The client writes the picture it presented (`--capture`, read back from
the swapchain after the blit) and a report. The script then renders the same view with `vanilla_offscreen`.

| Case | What happens | What compare.py requires |
|---|---|---|
| `start` | the default scene (`r_cam`, first shot: the golden seed's spawn area), zoom 1.0, five frames, no input | the presented picture equals the offscreen picture of the shot, pixel for pixel; camera and zoom are the shot's |
| `keys` | `d` held 0.8 s, `w` 0.4 s, Down 0.3 s, wheel in, in, out, then Escape | camera moved by more than a tile, zoom is 0.75, exit status 0, and the presented picture equals the offscreen picture of the camera and zoom the client reports |
| `drag` | left button held while the mouse moves by (+100, +60) pixels, then Escape | the camera moved by exactly the inverse-projected drag (world follows the mouse), and the picture equals the offscreen one |
| `resize` | the window is made 960 by 540 | the swapchain is 960 by 540 and the picture equals the offscreen picture at that size |
| `term` | SIGTERM | exit status 0 (the library turns the signal into a quit event; clean shutdown) |

Every case also requires: a hardware adapter (a software one fails unless `--allow-software`), a plain 8-bit surface format
(`Rgba8Unorm` or `Bgra8Unorm`, so the swapchain applies no colour conversion), and video driver `x11`.

"Pixel for pixel" is the rule of the final pass: the window copies the renderer's picture with no filtering. At zoom 1.0
and at the other zooms the picture is the same bytes the offscreen path writes; a difference is a bug of the presentation
path (format, swizzle, row padding, size), not a rendering tolerance.

## Speed limits

Every case also keeps the client's timing log (`--timing`, `timing.jsonl` next to `report.json`), and `compare.py` holds the run to
limits set on 2026-11-05 from three measurements at a load average of 11 to 22, with margin; they only get tighter:

| Limit | Value | Measured |
|---|---|---|
| time from the start of the process to the first picture (case `start`) | 4000 ms | 1100 to 1450 ms |
| a pass with nothing to draw, 95th percentile | 0.5 ms | 0.011 ms |
| putting a new picture of a moving camera together (step `compose`, cases `keys` and `drag`), 95th percentile | 3 ms | 0.2 ms |

`cadence.py` (not in the runner) holds `d` then `s` and prints, per window size and pan speed, the interval between new exact pictures, the time the scene thread took to answer a camera (median, 90th and 95th percentile), and how many cameras needed a canvas; `--render-profile faithful-cosmetic` measures the player's default look, `--client-args=--whole-canvases` the client without the part redraw. `moving_exact.py` (not in the runner) pans a built-up scene at walking and sprinting speed at two window sizes with `--check-exact` and fails when any picture the scene thread answered differs in one pixel from the exact picture of its camera. `profiles_agree.py` (not in the runner) checks that the debug and the release build present the same picture, and
`cargo run --release -p pz-client --example canvas_probe` that a picture shown from a scrolled canvas equals the exact one.

## Silence and scratch

The client's sound backend is chosen by `PZR_AUDIO` (silent here). The script also gives it the
dummy audio driver, an empty private runtime folder and an unreachable `PULSE_SERVER`, so no stream can reach a sound
server, and a scratch `HOME`; it never touches `~/Zomboid`. Everything lives in a temporary folder that is removed.

## Adapter

By default the client takes the best hardware adapter that can present to the window (`--adapter-name` pins one by part of
its name, from `PZR_CLIENT_ADAPTER` here). A machine with no GPU that can present to Xvfb fails the hardware check; a
64-bit software Vulkan driver (lavapipe) is used with `run_client.py --software` and `compare.py --allow-software` (the switch
goes to the client and to the offscreen reference, so both draw on the same kind of adapter). None is installed on the development
machine, so this path is untested.

## Output

`.local/engine/new/client_window/manifest.json`, and per case a folder with `presented.png`, `report.json`, `client.log`,
`offscreen/` and `offscreen.log`. The manifest says `blocked` when Xvfb, xdotool or `.local/config.toml` is missing
(compare.py then exits 3, BLOCKED in the runner).

Measured 2026-11-04 on the development machine (RTX 5080, Xvfb 1280x720, proprietary driver, Vulkan, `Bgra8Unorm`,
`Fifo`): 5 of 5 cases pass; a whole run takes about 30 s with the release build ready.
