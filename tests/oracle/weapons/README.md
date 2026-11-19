# Weapon probes on the stock client

Stock only through `tools/oracle/client_motion.py` behind `tools/oracle/resource_guard.py` (client lock, silent audio, scratch profile, private display; no Steam). One command each; every one waits for `.local/client.lock`.
Reports: `python3 tests/oracle/weapons/wpn_probes_report.py RUN` (round one) and `python3 tests/oracle/weapons/wpn2_report.py RUN [--part ...]` (round two). Goldens: `.local/golden/wpn_probes/`.

## Round one (2026-11-17)

| Probe | Script | Command |
|---|---|---|
| equip, menus, queue, held states | `tests/oracle/player_motion/wpn_equip_suite.lua` | `... --label wpn_equip --script tests/oracle/player_motion/wpn_equip_suite.lua` |
| melee timing, gun reload, hands leaving | `wpn_probes_suite.lua` | `... --label wpn_probes --script tests/oracle/weapons/wpn_probes_suite.lua --extra-lua tests/oracle/player_motion/wpn_equip.lua --seconds 2700` |
| melee delay only | `melee_gap.lua` | `... --label melee_gap --script tests/oracle/weapons/melee_gap.lua --seconds 600` |

with `python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos` in front.

## Round two (2026-11-18)

Each session is a suite whose blocks run as threads of their own (a coroutine cannot yield inside `pcall` in this runtime). Add `--lock-wait 21600` when other runs hold the client lock (the default wait is 30 minutes). All start with
`python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos`:

| Session | Command tail | What it holds | Time |
|---|---|---|---|
| gun, melee ring | `--label wpn2_gun --script tests/oracle/weapons/wpn2_gun_suite.lua --seconds 12000` | GUN-2 `share`, `lateral`, `line`, `options`, `floor`, `cursor`; the bat's ring on both sides, finer edges, `hitidx` | about 1.5 h |
| gun, weather and pointer | `--label wpn2_gun_b --script tests/oracle/weapons/wpn2_gun_b_suite.lua --seconds 3600` | `weather` (wind, rain, fog at 0), `cursor2` (the pointer's world line), `lateral` on both sides | 25 min |
| gun, failed roll | `--label wpn2_gun_c --script tests/oracle/weapons/wpn2_gun_c_suite.lua --seconds 3000` | `options` (FirearmUseDamageChance 1, 2, 3 at the pistol's 50 percent cell) | 8 min |
| melee | `--label wpn2_melee --script tests/oracle/weapons/wpn2_melee_suite.lua --seconds 7200` | `ringw` (reach and shove edge per weapon), `dmg`, `hitidx`, `pain`, `kind` | 45 min |
| melee extras, bag, drops | `--label wpn2_rest --script tests/oracle/weapons/wpn2_rest_suite.lua --extra-lua tests/oracle/traversal/drop_probe.lua --seconds 14000` | `floor`, `delays`, the bag menu trace, falls and stumbles (its `dmg`, `hitidx`, `pain`, `kind` rows are void: arm pain; see QUESTIONS) | 2.5 h |
| pilot | `--label wpn2_pilot --script tests/oracle/weapons/wpn2_pilot_suite.lua --extra-lua tests/oracle/traversal/drop_probe.lua` | a few cases of everything | 15 min |

Reports: `python3 tests/oracle/weapons/wpn2_report.py RUN --part gun|cursor|lateral|line|options|floor|weather|gun1|noise|melee|ring|ringw|kind|delays|drops|bag|aimcal`.

Scripts: `gun_shots.lua` (blocks `share`, `lateral`, `line`, `options`, `floor`, `cursor`, `cursor2`, `weather`, `aimcal`, `gun1`, `noise`), `melee_runs.lua` (blocks `ring`, `ringw`, `dmg`, `hitidx`, `pain`, `kind`, `floor`, `delays`), `bag_menu_trace.lua`, `tests/oracle/traversal/drop_probe.lua`.

Method rules learned (each cost a run): the spawn call lands a zombie at a random point of its square, so the position is set again and read back; every zombie is passed to `Pz.track` (`M.quiet()` removes untracked ones); the body turns slowly to the pointer, so the facing is waited out before it is read; panic and stress (zombies at the feet) and the arms' pain (swinging) grow over a long run and cut the shot's chance and the swing's damage, so they are held or reset; a weapon that breaks leaves the hands (the variable `Weapon` empty) and later clicks are bare-hand shoves; a corpse made by hand has no square and crashes the picker (kill a zombie instead).
Placement is exact; the reports read the real distance and angle back (`places`, `zs`).

Highlight probes (`tests/oracle/ui/probes/HL_callers.lua`, `tools/parity/object_highlight_outline/callers.py --part h2|h4|h6|h8`): `python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --lock-wait 21600 --label hl_callers --script tests/oracle/ui/probes/HL_callers.lua` (10 minutes).
