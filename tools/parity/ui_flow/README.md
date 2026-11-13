# Harness ui_flow

The client's game states and the solo start (interface step U6): the state machine (menu, queue, loading, game), the events of each frame, the start of a new game by the
shipped new-game screens, the loading screen, leaving the game and the new Lua world, the game modes, and the title screen's picture. Spec: `spec/ui/boot-and-flow.md`
(B3, B7, B10 to B17, B21 to B25, B30 to B33), `spec/audio/ui.md` UA6. Plan: `docs/plans/agent-queue.md`, "User interface".

```
python3 tools/parity.py run ui_flow
cargo run -p pz-client --release --example menu_input_probe -- --script tools/parity/ui_flow/flow.jsonl --cache /tmp/ui_flow/cache --out /tmp/ui_flow/flow --trace /tmp/ui_flow/flow/trace.jsonl --frames 2800
cargo run -p pz-client --release --example menu_input_probe -- --script tools/parity/ui_flow/menu_background.jsonl --engine-background on --cache /tmp/ui_flow/background_cache --option doVideoEffects=false --out /tmp/ui_flow/background --frames 260
cargo run -p pz-client --release --example ui_draw_probe -- --out /tmp/ui_flow/modes --scripts U6_game_modes.lua
python3 tools/parity/ui_flow/compare.py --engine /tmp/ui_flow
python3 tools/parity/ui_flow/compare.py --self-test
python3 tools/parity/ui_flow/window_flow.py --out /tmp/ui_flow_window     # the real client on a hidden display, real clicks, about 70 s
```

## Engine side

`menu_input_probe` runs the script `flow.jsonl` frame by frame on the client role of the Lua host with the state machine (`LuaHost::run_frame`): it starts the solo game by the calls the
oracle's mod makes (the new-game screen's own buttons), presses NEXT on each screen, waits through the loading screen, clicks, pauses and unpauses the game, leaves it, and reads the Lua's
state at five moments (`eval` rows). `--trace` writes one line per frame: the screen and the events fired. `menu_background.jsonl` takes pictures of the title screen at rest, at the flash's peak and
after it (`--engine-background on` paints the engine's own background behind the menu; `--option doVideoEffects=false` because the stock's pictures of the still title were taken with the option off: with it on the video plays, checked by `tests/oracle/ui/video_flow_check.py`). `ui_draw_probe` runs the oracle's probe `U6_game_modes.lua` (the game mode registry) in the stock probe format.

## Oracle side (recorded runs under `.local/ui`, never committed)

`s5-census` (first firings of a new solo game), `u6-gamemodes` (`python3 tools/oracle/ui_oracle.py --accept-tos --label u6-gamemodes --script tests/oracle/ui/probes/U6_game_modes.lua`),
`u6-flow` (`python3 tools/oracle/ui_oracle.py --accept-tos --label u6-flow --solo --loading-shots 1,3,6,9,12,16,20,25,30,36,40,44 --script tests/oracle/ui/probes/C_world_boot_events.lua`:
pictures of the loading screen and the cache folder's file list), `lightning-novideo` (the title screen without the video).

## What is compared

Rows F1 to F11 of `compare.py` (top of the file). `expected.txt` lists what the harness cannot judge yet (the flash's peak: the painter has no additive blend); a listed row that no longer
differs fails the run as stale. The world and the player are not part of the start yet (deviations D245, D249); the video is checked by `tests/oracle/ui/video_check.py` and `video_flow_check.py` (spec/ui/video.md).
