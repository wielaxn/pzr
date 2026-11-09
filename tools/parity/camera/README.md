# camera harness

Replays the stock camera's scripted runs through the real plugin. See `scenario.toml`.

- Golden: `.local/golden/camera/camsuite3/mod_output.jsonl` (run `camsuite3` of `tests/oracle/camera/suite.lua`; not committed).
- Engine side: `cargo test -p pz-camera --release --test oracle_replay` and `cargo test -p pz-player --release --test oracle_speeds`, with
  `PZR_CAMERA_REPORT=<file>` set to collect one JSON line per check.
- Run: `python3 tools/parity.py run camera`.
- The checks are the Rust ports of the checkers in `tests/oracle/camera/` (`check_follow.py`, `check_zoom.py`, `check_pan.py`,
  `check_speeds.py`); the thresholds are theirs where they had one. The frame-by-frame pan bounds (`WORST_PAN_FRAME_UNITS`,
  `MEAN_PAN_FRAME_UNITS`, and the glide bounds) are new: the checker compared the end of a hold only.
- Not replayed (no oracle data, source only in the spec): vehicle pan, joypad pan, split screen, culling margins, the zombie terms of the
  automatic zoom. They are implemented from the spec text and marked unconfirmed in the code docs and the ledger notes.
