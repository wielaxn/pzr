# Population wave: working notes (sim.pop open items)

Written 2026-11-06 by the spec writer / harness author closing the `sim.pop` open items (Track C, oracle only: the decompiled game, `../pzr-reference` and the
shipped Lua's behaviour were not read; no edit under `crates/`; nothing committed). Refresh after each round. For a fresh agent: read this, then
`python3 tools/open_items.py --area sim.pop`, then `spec/sim/zombie-population.md` (P1 to P22 and later), then the section of the item you continue.

## Layout of this folder

| File | What |
|---|---|
| `pw.py` | Driver: one persistent scratch stock server (probe mod `tests/oracle/zombies/PzrZed.lua`), protocol bots, a folder of job files run in the order of their names against the same world. `python3 tools/oracle/resource_guard.py run --role pop -- python3 tests/oracle/pop_wave/pw.py serve --label PWn [--jobs DIR] [--port N] [--sandbox K=V ...]`. A job is `def job(S):` using the session helper S (`census`, `go`, `stay`, `trip`, `clear`, `sound`, `indoor`, `intensity`, `blocks`, `opt`, `console`, `log`). `ABORT` file in the jobs folder ends the running job at its next census or walk. `STOP` ends the server; 40 minutes with no job also ends it. |
| `jobs/`, `jobs_b/` | Job files of the sessions (a finished job is renamed `.py.done`). `hold/` has jobs not run or superseded. |
| `an.py` | Printouts: `an.py LABEL list`, `diff TAG_A TAG_B`, `events [KIND]`, `passes JOB PLACES PASSES`. |
| `model.py`, `check.py` | (to come) the model and checker of the new rules; the old ones stay in `tests/oracle/sim/model_population.py`, `check_population.py`. |

Output of a session: `.local/golden/zombies/PWn-<stamp>/` (lines.jsonl: one set per census `JOB.tag`; events.jsonl). Never committed.

## Rules learned (traps)

- **Sandbox options of the population library are read at server start only.** `setValue` on the running options reads back but changes nothing for respawn
  (RespawnHours 1 / unseen 0 / multiplier 1 with `applySettings`: 0 zombies back after 6 and 49 hours; the console `reloadoptions` did not reload the sandbox file).
  Every option set of the library (Respawn*, Redistribute, Rally*, PopulationPeak*, FollowSoundDistance) needs its own server start (`--sandbox ZombieConfig.X=V`).
  Options read by the Java side at the moment of use (`MetaEvent`, `Helicopter`, `ZombieLore.TriggerHouseAlarm`) do change at run time.
- **The protocol bot walking through a town sets off building alarms** (log line `SendAlarm at [x , y]`; sound radius 600, volume 600, heard by the sound hook
  as hundreds of entries). An alarm pulls records from far away; a census a few seconds after such an arrival shows 75 of 116 outdoor zombies in intensity-0 chunks.
  Before any redistribution or arrival measurement: `ZombieLore.TriggerHouseAlarm=false`, `MetaEvent=1`, `Helicopter=1` (run time), and check the log for `SendAlarm`.
- Bot speed: 8 and 12 tiles/s accepted, 16 accepted once, 32 tiles/s gets the bot kicked (`UI_Policy_Kick`); the driver reconnects after a kick only inside `walk`.
- The session helper keeps `walk_speed` between jobs: the driver resets it to 12 at the start of each job.
- A job file moved while it runs breaks the old driver (fixed: the rename is guarded).
- Day length: `setMinutesPerDay(0.5)` gives 0.73 game hours per second; 0.25 gives 1.46 (not yet tested whether the library keeps up).
- Game hour = 225 s at the normal day length (90 minutes): a 250-tile walk at 12 tiles/s costs 0.1 game hours.
- The loaded window of a bot: chunks x in [cx-10, cx+13], y in [cy-7, cy+8] (24 by 16 chunks = 192 by 128 tiles; 576 chunks = 24 by 24 in some places).

## Runs (labels under `.local/golden/zombies/`)

| Run | Config | What | Verdict |
|---|---|---|---|
| `PW1` | start options respawn 12/6/1, redistribution 0 | smoke (sound hook works, `mpd` 0.5 and 0.25 rates, bot speed 16 ok, 32 kicked) and a first sound job in an emptied home area (alarms and the bot's death not yet known) | the smoke part and the sound arrivals (E 14, W 13, N 5, S 0, centre 7 within 20 s; console `gunshot` radius 600 at 470 tiles east gave 41 more) are valid; the server was stopped by a driver bug |
| `PW2` | stock, run-time option changes | runtime options do not reach the library (RespawnHours 12 or 1 gave 0 and 1 zombies back); alarms went off (4 `SendAlarm` lines) as the bot walked through the town; the bot died at P2; **everything after age 116 h is spoiled by alarms** | only `06_apply` (option test) and `00_scan` (stored intensity per 64 and per 256 block) are valid |
| `PW3` | start options redistribution 0, respawn 12/6/1, `Alarm=1`, `MetaEvent=1`, `Helicopter=1`, port 27770 | respawn series from the home window | see the spec section "second round" |
| `PW4` | stock library options, `Alarm=1`, `MetaEvent=1`, `Helicopter=1`, port 27780 | sound pull, redistribution tour (ten places, four passes), indoor reloads, cell tiling, pull distances, two players, ramp, events | running |

## Findings so far (round 1)

- Respawn adds **rally groups**: in `PW3` the home window (37.5 percent of the cell) got exactly 10 outdoor zombies in a tight cluster (about 40 by 30 tiles) in 3 of 6 trips,
  20 in one, 0 in two, 6 in one (a group cut by the window edge). Sizes are multiples of 10 at `RallyGroupSize` 20 and variance 50: group size looks fixed here.
- A sound makes the unloaded records within about 80 to 100 tiles of it walk toward it; they become real zombies where they enter the loaded area (arrivals 2 to 12 seconds after the sound,
  at the borders that face the sound, also N and S borders when the sound is within about 100 tiles of them). A building alarm (radius 600, volume 600) does this for the whole town.
