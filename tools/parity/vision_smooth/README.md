# vision_smooth harness

Task VIS-SMOOTH step 1 (`docs/plans/agent-queue.md`, owner report of 2026-11-15): in the stock the cone in front of the player (the lit region, the shadow
outside the cone, the cut-aways that follow the could-see flags) does not follow the character instantly when it moves, turns or the camera pans; ours looks
instant. This harness records, per update and per frame, what the stock does over time, and what ours does, with the same key scripts on both sides, and measures
the lag and the smoothing. It is a measuring tool; the rows it finds are folded into `spec/render/vision-darkening.md` by a spec writer
(`spec/QUESTIONS.md`, "Vision cone smoothing").

## One command each

```
# 1. the stock capture: one session (about 4 GB, the client lock, a hidden display), all scenarios (about 17 runs, 3 to 4 minutes after the start)
python3 tools/parity/vision_smooth/stock.py --scenarios all --out .local/golden/vision_smooth/<set> [--lock-wait 3300]
#    a group (turn walk pan door) or names (scenarios.py); --shots 36,40,44 pauses the world at those updates and takes a picture of each

# 2. what the stock does: lags, cadence, smoothing, noise (no client)
python3 tools/parity/vision_smooth/analyse.py .local/golden/vision_smooth/<set> [--scenarios a,b] [--json OUT.json]

# 3. ours: the same scripts, window-less (a second each): the facing our cone takes, the body, the twist, the camera
python3 tools/parity/vision_smooth/ours.py log --scenarios all --out .local/golden/vision_smooth/<set>/ours
python3 tools/parity/vision_smooth/compare.py --stock .local/golden/vision_smooth/<set> --ours .local/golden/vision_smooth/<set>/ours

# 3b. ours' flags (the viewer of our played character, renewed by the timer of D600; `--flag-log` of our client), the same reader and the gates of the spec
python3 tools/parity/vision_smooth/ours.py flags --scenarios turn,walk,pan --out .local/golden/vision_smooth/<set>/ours_flags
python3 tools/parity/vision_smooth/analyse.py .local/golden/vision_smooth/<set>/ours_flags
python3 tools/parity/vision_smooth/gates.py .local/golden/vision_smooth/<set>/ours_flags      # G1 to G6 and G8's flag part: PASS or FAIL per gate
python3 tools/parity/vision_smooth/compare.py --stock .local/golden/vision_smooth/<set> --ours-flags .local/golden/vision_smooth/<set>/ours_flags

# 4. pictures: ours at chosen updates (window on a private hidden display, takes the client lock), then the lit region of any picture series
python3 tools/parity/vision_smooth/ours.py pictures --scenario turn90_aim_r0 --updates 36,40,44,60 --out DIR
python3 tools/parity/vision_smooth/pic_report.py --pictures DIR --scenario turn90_aim_r0

# 5. the RUNNING game as a video (a frame is not a held world): ours on a private Xvfb with real events, the stock's window from the same session as the data
python3 tools/parity/vision_smooth/ours_video.py --cases turn180,walk_e --display xvfb --out .local/golden/vision_smooth/<set>/ours_video     # about 90 MB a second: delete after reading
python3 tools/parity/vision_smooth/ours_video_report.py .local/golden/vision_smooth/<set>/ours_video/turn180 --event pointer_w
python3 tools/parity/vision_smooth/stock.py --scenarios turn180_aim_r0 --video --out DIR ; python3 tools/parity/vision_smooth/video_report.py DIR --scenarios turn180_aim_r0

# 6. another update rate of the stock (the display's rate alone does not change it): --refresh 30 --option frameRate=30 --option vsync=true --option uncappedFPS=false
# 7. the analysis against old stock data (the face probe of vision.md V37): from_coneface.py RUN TAG --out DIR --name turn180_aim_r9, then analyse.py DIR
# 8. unit tests of the readers and the lag measures, on made-up runs
python3 -m unittest tests/test_vision_smooth.py
```

The stock side needs `.local/oracle-install`, a hidden display (gamescope), `xdotool`, the resource guard and the client lock (`tools/oracle/client_motion.py`,
`docs/parity/oracle.md`); it is silenced and uses a scratch profile, never `~/Zomboid`, never Steam. Ours is the release `crates/target/release/pz-client`, always with
`-nosound`, window only on the private display of `tools/parity/client_window/run_client.py` (`Display`, `client_env`).

## What the stock probe reads (`tests/oracle/vision_smooth/vis_replay.lua`)

At every update of a scenario, for a fixed box of 27 by 21 world squares (the doorway scenario 27 by 15): per square one hex digit of flags (can-see, could-see,
seen), the dark multiplier and its target (a letter each, steps of a twentieth) and the red byte of the square's light; the player's place, look vector
(`getLookVector`), animation angle, twist, aim flag; the camera offsets and its target and right-click offsets; the pointer. For the doorway also the objects of
99 squares (sprite, class, alpha and target alpha for player 0) at every update and, at every drawn frame, those of seven squares of the east wall. The scripts are the
key scripts of `tools/parity/player_motion` (`scenarios.py` builds them with its `scripts.scenario` helpers); input is applied at update granularity (auto-walk and
force flags: no key events), except the aim button, the pointer and the pan key, which are real events on the hidden display (not update exact: the response times are
measured from the update the look vector first moves, not from the command).

## Scenarios (`scenarios.py`)

`turn90_aim_r0..2`, `turn180_aim_r0..2` (aim button held, the pointer moved from east to south, or to west, standing), `walk_e_r0..2`, `run_e_r0..1` (from rest),
`keyturn90_walk_r0..1` (walking east, then south), `pan_e_r0`, `pan_n_r0` (the pan key held with the pointer 400 pixels away, the player standing), `door_in_r0..1` (a
walk west from 12 squares east of a house through its open east door into the room). A repeat stands on ground nobody has looked at (windows of nothing but ground
tiles 50 squares apart, `find_open.py`; `map_view.py` prints the squares of the map as ASCII). Screen compass directions as in `player_motion/scripts.py`.

## Limits (see the report in `spec/QUESTIONS.md`, "Vision cone smoothing")

- gamescope's window (the paced display) is black to x11grab for our Vulkan window (the stock's GL window is readable): ours is recorded on Xvfb, which has no vblank (passes of 16.7 ms on average, 12 to 20 at times).
- A paused world (`--shots`) shows the state the light reaches after the pause, not the lag of a running game: only the picture of the polygon (same frame) and the settled
  light can be taken that way. Pictures of the running game need a video of the window (`video.py`, where built).
- The doorway's alpha and the flags are the numbers of the Lua API; what is drawn is the picture.
- The seen memory is a state of the chunk: a repeat on seen ground shows no fresh squares; the analysis prints the share of the box unseen at the start of each run.
