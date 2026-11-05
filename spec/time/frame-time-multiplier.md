# Frame-time multiplier: how the server and the client scale one update

Ledger id: time.rates.001 (answers the smoothing and clamp parts; time.rates.002 stays open)          Tier: exact (formula), statistical (jitter)
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/time/frame-time-multiplier.md"

## Behaviour

Every update of the game world is scaled by a number that says how long the update lasted compared with a 30 per second
update. The Lua-visible form is `getGameTime():getThirtyFPSMultiplier()`; the plain `getMultiplier()` is 1.6 times
larger (it includes a constant 0.8 and the factor 1.6 that the thirty-per-second form divides out), and the game clock,
thirst, hunger and walking distances are driven by it, so an update that took twice as long moves things twice as far.
The dedicated server and the client compute the number differently: the server smooths it, the client does not.
All values below are of the thirty-per-second form, "m".

## Rules

- **M1 Server.** After every server update the server measures the time since the end of the previous update `dt`
  (whole milliseconds), forms `f = 1000 / dt`, and moves its running rate `avg` toward it: `avg = avg + min((f - avg) *
  0.05, 1.0)`. Then `m = 30 / avg`. So the rate follows the true update rate with a weight of 5 percent per update and
  can rise by at most 1 per update (falls are not capped). Evidence: server runs with fixed work per update (run ids in
  the provenance entry): m = 2.999 at 10 updates per second, 4.500 at 150 ms per update (6.667 per second), 9.000 at
  300 ms; the per-update rate change against `(f - avg)` has slope 0.0501 (300 ms run, 567 updates) and 0.0471 (150 ms
  run, 1,169 updates); after a single 1,001 ms update the next readings are 3.1437, then 2.8455 (the next cycle is short,
  so `avg` rose by exactly 1.0, from 9.543 to 10.543), then 2.8555, 2.8637, 2.873 (the 5 percent decay back toward 10).
  (.local/rates/20261104T032014Z-da9f41, T031314Z-452860, T031645Z-b2d5c5, per-update series `tf`.)
- **M2 Start.** The first reading of a server run is 0.5 (avg 60 = the frame-rate cap's value before any update); within
  one update it is already about 3.1, so the start is not an exponential run from 60. The first updates after the
  start are not specified (the engine may begin at the steady value). (Series `tf`, first two entries, all runs.)
- **M3 Client.** On the client `m = 30 * dt`, with `dt` the seconds between the start of this frame and the start of the
  previous frame (one update per frame), with no averaging of the multiplier: 0.5 at 60 frames per second, 1.25 at 24,
  0.208 at 144. Oracle: the mean of m in each of 12 phases (frame caps from 24 to unlimited) equals `30 / frame rate`, and across
  the 44,361 updates of a client run the recorded m has correlation 0.992 (slope 0.985) with `30 * dt` from the wall-clock stamps
  of the same updates (`.local/rates/client-20261104T020854Z-f227d7/mod_output.jsonl`). The per-frame form (no smoothing) is
  **source only**: within one phase the correlation with the stamp interval is only 0.47 for one frame and at most 0.61 for a
  two-frame mean, because the stamps have 1 ms resolution and are taken later in the frame than the game's own frame time, so the
  oracle cannot tell a single frame from a short mean. Needed to close: a client mod that reads the multiplier and the
  high-resolution time in the same update (the Lua clock is milliseconds).
- **M4 Upper limit on the client (source only).** The raw multiplier is limited to 5.0 (m to 2.5, a frame time of 83 ms
  or more); no oracle frame was that slow (largest m seen 0.634). Needs a client run starved to under 12 frames per second.
- **M5 What it scales** (observed): the game clock moves `(1 / minutes per day) / 60 * raw multiplier / 2` hours per
  update, so game seconds per wall second stay 16.0 (to 0.5 percent) whatever the update rate on the server (15.99 at
  10 per second), and fall short only by the stalls the server's smoothing hides: 15.46 to 15.56 with a 1 s stall every 30 s.
  The server therefore loses stalled time and does not catch up. On the client the clock is exact to rounding.
- **M6 Sleeping** raises the raw multiplier to 200 * (30 / frame cap) when every local player sleeps (solo and client);
  measured as 359.7 on the server with all players told to sleep each update (a different path, the sleeping server's
  own factor). Source only for the client value.

## Ranges and edge cases

Stalls, load and the frame cap change `dt` only; the multiplier has no other input. Minimum server update spacing is
100 ms (a ceiling of 10 per second), so m is 3 in a healthy server; it exceeds 3 only when an update runs long.

## Lua-visible API

`getGameTime():getThirtyFPSMultiplier()`, `getMultiplier()`, `getTrueMultiplier()`.

## Harness

`tools/bench/rates.py` (server) and `tools/oracle/client_rates.py` (client), series `tf` and `stamps`; the check of this
spec is the model run in the provenance note (`tests/oracle/ownership/` has no code for it; the numbers above come from a
script run over the stored series).
