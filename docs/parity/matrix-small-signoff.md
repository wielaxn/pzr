# Locomotion matrix: the `small` differences that stay (for the owner to sign)

Written 2026-11-12 by the harness author (task MX-SEV of `docs/plans/agent-queue.md`). Owner policy of the same day: in a parity matrix `visible` and `large`
differences are bugs to fix; a `small` one may stay only when it is genuinely not noticeable to a player. This file is the list of what stays, with the reason
each group is unnoticeable. Nothing here is accepted until the owner signs it; the fixes for these (cheapest first) are in
[matrix-small-backlog](matrix-small-backlog.md). Numbers are of the run `.local/matrix-mxsev-final` (release binary of 2026-11-12 19:26, 607 scenarios
compared, 244 match, 363 differ: 184 large, 29 visible, 150 small); the rules are `severity_reasons()` in `tools/parity/player_motion/matrix.py` (rules version 2).

## The line between `small` and `visible` (needs the owner's decision: thresholds)

A differing scenario is `visible` when any one of these holds; `large` has its own, higher line. Every limit is applied only to a variable that is itself
outside its tolerance (a scenario with stock repeats widens the tolerance to twice its own spread, so a place error that sits inside the stock's own repeat
noise is not a difference).

| what | `visible` from | `large` from | where it comes from | owner decision |
|---|---|---|---|---|
| place (path error from the place at update 0, or net or path length) | 0.1 tile | 0.5 tile | the A and D report's gate (the line the matrix has used since it was written) | keep? |
| body angle (sustained 2 updates) | 0.1 rad (5.7 degrees) | 0.5 rad | the line the matrix has used since it was written (not measured against a screen) | keep? |
| speed (sustained 2 updates) | 0.5 tile/s | none | the line the matrix has used since it was written (a quarter of the walking speed) | keep? |
| crawl updates (a direction key held, speed under a quarter of the steady speed), the two sides' counts | 3 updates, not counting updates at which the two speeds agree within 0.09 tile/s and only the line falls between them (`crawl_straddle`) | 10 updates (counted strictly) | 3 updates are 50 ms of a stumble; the line is a threshold artifact when the speeds agree | keep? |
| **pose: a clip's blend weight differs** | by more than 0.1 for 3 updates in a row | none | `pose_visibility.py`: a weight w puts the hand off by w times the 29 to 48 cm that two clips' hands are apart (quartile to median of 120 clip pairs of the stock's own bone dumps): 0.1 is 2.9 to 4.8 cm | **new: decide** |
| **pose: a clip live on one side only** | 0.1 for 3 updates (absent = under 0.02) | none | the same | **new** |
| **pose: a turn flag differs and the live node set differs in the same update** | 3 updates in a row | none | the flag changes which clip plays | **new** |
| **pose: spine twist target differs** | by more than 3 degrees for 3 updates in a row | none | the stock's pose pipeline moves a hand or forearm bone 0.76 cm per degree of twist (211 aiming dumps, 0.72 to 1.01): 3 degrees are 2.3 cm, the eye's limit of about 5 cm is 6.5 degrees; 3 is the strict reading of "not noticeable at all" | **new: 3 or 6.5?** |

What was assumed (the measurement is `python3 tools/parity/player_motion/pose_visibility.py`, from the stock's own bone dumps `pose-a`, `pose-b`,
`twist-states`, 375 dumps, whose pose twist_check.py rebuilds within 0.001): a standing character is 1.8 m tall (the model has no unit of its own; the head
bone sits at 0.93 of the height, which gives 228 cm per model unit), and 5 cm of hand motion (about 3 percent of the height, about 3 degrees of the arm at
the shoulder) is what a player tells apart on the screen at the default zoom; no screen capture was measured for that. Sensitivity: with the twist limit at
6.5 degrees instead of 3, 3 scenarios turn back from `visible` to `small` (`mash_run_1`, `mash_walk_1`, `pose_aim_ne_none`); the weight limit (0.05, 0.1 or 0.17)
changes nothing in this run. Three updates in a row (50 ms) is the least that is not a blend starting one update earlier or later, which the stock's own repeats
show.

What the pose criteria changed on this run (same data, old rules against new): old rules 184 large, 22 visible, 157 small; new 184, 29, 150. Fifteen
scenarios went from `small` to `visible` by a pose reason (the standing pivot `standaim_e10`, `_e20`; `pose_aim_nw_*` 9, `pose_aim_ne_none`, `pose_aim_w_n`;
`mash_run_1`, `mash_walk_1`), eight went from `visible` to `small` because the variable that carried the size is inside the scenario's own stock noise
(`aim_e400_n_run`, `aim_e400_ne_walk`, `aim_e400_sw_run`, `aim_e400_sw_walk`) or is a threshold artifact (`adspam_owner_ad`, `pose_walk_s_n`,
`noaim_e400_n_walk`, `noaim_n400_n_walk`).

## What stays, by group (150 scenarios)

Largest values over the group's scenarios: place = largest path error over the clean stretch (tile); body = largest sustained 2 updates (rad); wt = largest
node weight difference sustained 3 updates; twist = largest sustained 3 updates (degrees; in brackets the largest single update). Every group has: no
sustained weight difference above 0.1 (the largest is 0.021), no clip on one side only, no turn flag and node difference for 3 updates, no sustained twist
above 3 degrees (the largest is 2.58).

| group (cause; fix in the backlog) | n | place | body | speed | wt | twist | why a player cannot see it |
|---|---|---|---|---|---|---|---|
| **A. place kept in 64 bits against the stock's 32** (PL-M7, LM4): `adspam_lead_sprint_e_p4`, `adspam_rest_run_e_p4_g1`, `adspam_rest_run_se_p4_g1`, `adspam_rest_sprint_se_p2`, `circle_sprint_wdsa_6`, `reststeady_sprint_e`, `reststeady_sprint_s`, `reststeady_walk_e`, `reversal_walk_da`, `sneak_turn_walk_d_s`, `sneakpose_aim_s_n_sneak`, `stop_walk_d`, `turn_walk_d_a`, and the four whose crawl count is a threshold artifact of the same speed difference (`adspam_owner_ad`, `pose_walk_s_n`, `noaim_e400_n_walk`, `noaim_n400_n_walk`) | 17 | 0.059 | 0.0002 | 0.033 | 0.0085 (0.0001) | 0.012 | 6 cm at most after 4 to 12 tiles of travel (0.5 percent); speed 0.03 tile/s is 1.5 percent; the crawl differs by 3 updates at speeds 0.03 tile/s apart; no pose variable differs |
| **B. spine twist logged one update early** (the stock logs it after the update's body step, ours before; the pose reads the value before the step, so the bones agree): `adspam_lead_run_sw_p4`, `adspam_lead_walk_e_p2`, `adspam_rest_run_sw_p4`, `adspam_rest_sneak_sw_p4`, `adspam_rest_walk_n_p8`, `adspam_rest_walk_s_p4`, `circle_owner`, `circle_run_asdw_10`, `circle_sprint_wdsa_8`, `mash_sprint_1`, `mash_sprint_3` | 11 | 0.033 | 0.0009 | 0.036 | 0.004 (0.0003) | 2.58 (8.2) | the sustained difference is one body step of the twist (2.58 degrees = 2 cm at the hand) and only at key changes; the body, nodes and weights agree |
| **C. a turn ends 0.004 to 0.016 rad short in the stock, ours snaps to the target**: `adspam_lead_walk_sw_p2`, `adspam_rest_run_s_p4`, `adspam_rest_sneak_sw_p2`, `circle_run_wdsa_6`, `mash_walk_10` | 5 | 0.025 | 0.0163 | 0.037 | 0.0003 | 0.93 | 0.93 degrees of body angle at most, held for the rest of the walk; the direction of travel is the key's, not the body's |
| **D. sneak run clip step**: `sneak_run_d`, `sneak_run_w` | 2 | 0.031 | 0.0001 | 0.033 | 0.0001 | 0.004 | the clip's time differs by 7 ms for 2 updates, no node or weight difference |
| **E. the stock's place jumps 0.06 tile at update 21 of the fence scenarios** (one stock run each; a hitch or a rule): `fencebody_low_walk_e`, `fencebody_low_walk_w`, `fencebody_tall_walk_e` | 3 | **0.0997** | 0.0001 | 0.070 | 0.105 at one update | 0.005 | **not signed: the place error is 0.0003 tile under the `visible` line and the stock has one run of each; a second stock run decides (a hitch of the stock is no target; a rule is a fix)** |
| **F. inside the scenario's own stock noise**: `aim_e400_sw_run`, `aim_e400_sw_walk` (stock repeats part by 0.4 tile and 0.44 rad; only the root direction 0.0026 rad = 0.15 degree is repeatable), `aim_e400_n_run`, `aim_e400_ne_walk` (twist only, 0.26 degree) | 4 | 0.42 | 0.44 | 0.38 | 0.62 | 0.25 | the stock differs from itself by as much between its own runs; what repeats is 0.15 degree of root direction and 0.26 degree of twist |
| **G. facing 0.002 rad**: `sneakpose_aim_s_w_sneak` | 1 | 0.033 | 0.0005 | 0.025 | 0 | 0.04 | 0.1 degree of facing |
| **H. pointer-driven, one stock run, every difference inside the pointer repeat noise** (class `pointer`: not a bug until a second stock run says the stock repeats): `aim_*`, `noaim_*`, `pan_*`, `pose_*`, `sneakpose_*` (107, list below) | 107 | 0.053 | 0.077 | 0.040 | 0.021 (0.020) | 0.89 (7.7) | the largest values are far inside what the stock's own pointer repeats part by (0.37 tile, 0.44 rad, weight 0.63, twist 8.6 degrees at the 95th percentile); the largest sustained twist is 0.89 degree; flags and nodes differ for at most 4 updates, never with a different clip live for 3 |

Not on this list because they are not `small`: the 184 `large` (178 of them one cause, the script runner ignoring the start facing) and the 29 `visible`; see
"Matrix visible and large causes" in `docs/plans/agent-queue.md`.

## Group H, the pointer-driven small ones (107)

`aim_e400_e_run`, ... (every `aim_*`, `noaim_*`, `pan_*`, `pose_*` and `sneakpose_*` scenario that differs and is neither `visible` nor in the groups above;
the full list with each scenario's numbers is `.local/matrix-mxsev-final/matrix.json`, `scenarios[]` with `severity: small` and
`repeatability.class: pointer`; the report `matrix.txt` prints them in "ranked differences").

## Signing

Owner: the five thresholds above (place 0.1 tile, body 6 degrees, speed 0.5 tile/s, the crawl line, and the new pose limits: weight 0.1 and twist 3
degrees, 3 updates in a row), the assumption (1.8 m, 5 cm at the hand), and groups A to D, F to H as "may stay"; group E stays unsigned until a second stock
run exists. Signed: not yet.
