# locomotion_matrix harness

Every stock scenario of the motion oracle that has a clean golden, ours against the stock, per update, in one sweep: the place, the speed, the body angle,
the facing, the spine twist, the turn flags, the live nodes of every animation layer, the clip weights and times and the root motion; first divergence,
largest and rms error per variable per scenario, crawl updates and net progress; family tables and a ranked list of what differs. Started 2026-11-12
(owner request: stop finding the next gap one at a time). The driver is `tools/parity/player_motion/matrix.py` (its docstring is the reference);
the section "Locomotion and animation matrix" of `docs/parity/oracle.md` has the method, the tolerance table, the results and the open items.

## One command each

```
python3 tools/parity.py run locomotion_matrix            # release build of pz-client, ours played for every scenario (no window, about 2.5 minutes), compare, regression gate
python3 tools/parity/player_motion/matrix.py             # the same sweep without the runner: plays ours into .local/matrix/ours, writes .local/matrix/matrix.txt and matrix.json
python3 tools/parity/player_motion/matrix.py --ours DIR  # compare a folder of our logs that exists (no play)
python3 tools/parity/player_motion/matrix.py --noise     # the stock's own repeat noise per variable, and the scenarios the tolerance table would fail (the table's source)
python3 tools/parity/player_motion/matrix.py --ours .local/matrix/ours --detail start_run_d --range 0:40     # one scenario per update, stock | ours
python3 tools/parity/player_motion/matrix.py --accept    # after a run that was looked at: write it as the baseline the runner gate compares with
```

The runner step plays ours through a copy of the release client (`pz-client-snapshot`, so a rebuild by someone else cannot change the binary in the
middle of a sweep) with `-nosound`, no window, in `{engine_out}/locomotion_matrix`. It never starts the stock: the goldens are `.local/golden/player_motion/*`.
The compare exits 3 (BLOCKED) without a baseline (`.local/matrix/baseline.json`) or a golden, 1 when a scenario that matched now differs, a differing one's
severity got worse (small to visible or large, visible to large) or its path error grew by more than 10 percent, 0 otherwise. The baseline records severity,
the reasons and the pose numbers per scenario (`severity_rules` in its meta; a baseline without it gates match and differ only). `--strict` exits 1 on any scenario outside its tolerance.

## What is compared and what is left out

See the docstring of `matrix.py`. Left out with a reason in the report: scenarios with no clean stock run (frame-time hitches), scenarios whose every clean stock run was played by a wounded character (listed apart as "stock state differs", neither match nor differ: a walk or run variable 0.1 or more under 0.8 and 0.65 outside trees, player-locomotion PL-B7), real key events (`keysmode_*`),
scenarios whose keys differ from the script's (the script changed since the capture), scenarios with a weapon in hand (`equip`: our script runner has no equip event),
and the stretch after the first obstacle (the stock climbs a fence or is held by a wall edge where ours is not) or after the first picture of a `pose_*` scenario.

## Severity, repeatability, the pose limits (MX-SEV, 2026-11-12)

`severity_reasons()` in `matrix.py` classes every differing scenario `large`, `visible` or `small` and prints the reasons (`matrix.txt`, "visible and large scenarios and why";
`matrix.json`: `severity_reasons`, `pose`, `repeatability`). The pose limits (clip weight 0.1, twist 3 degrees, 3 updates in a row) come from
`python3 tools/parity/player_motion/pose_visibility.py` (the stock's bone dumps; assumption 1.8 m character, 5 cm at the hand). The report prints the totals with and
without the unrepeatable scenarios. What stays `small` is signed in `docs/parity/matrix-small-signoff.md`; the backlog of fixes is `docs/parity/matrix-small-backlog.md`.
Do not `--accept` a baseline before every change against the old one is an improvement and the owner has signed the thresholds.
