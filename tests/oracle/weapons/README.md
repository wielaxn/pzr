# Weapon probes on the stock client

Stock only through `tools/oracle/client_motion.py` behind `tools/oracle/resource_guard.py` (client lock, silent audio, scratch profile, private display; no Steam). One command each; every one waits for `.local/client.lock`.
Reports: `python3 tests/oracle/weapons/wpn_probes_report.py RUN` (round one) and `python3 tests/oracle/weapons/wpn2_report.py RUN [--part ...]` (round two). Goldens: `.local/golden/wpn_probes/` (round one), `wpn_probes2/` (round two), `wpn_probes3/` (round three).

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

## Round three (2026-11-22): the experience of a hit and the knife's attack kind

WPN-PROBE-XP-1 and WPN-PROBE-MELEE-2b: one session, `wpn3_xp_suite.lua` (blocks `xp`, `xpshove`, `xpstomp`, `xpmulti`, `xpend`, `xplevel`, `xpkill`, `kind2b` of `melee_runs.lua`), about 25 minutes. With `python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos` in front:

| Session | Command tail | What it holds |
|---|---|---|
| full | `--label wpn3_xp --script tests/oracle/weapons/wpn3_xp_suite.lua --lock-wait 21600 --seconds 9000` | 20 swings each of bat, axe, machete, kitchen knife, hammer, spear and plank at a zombie 0.9 to 1.3 tiles ahead (the weapon's own distance, skill 0, endurance 1.0 before each swing); the shove key at a standing zombie (bare hands 20, bat in the hands 5) and the stomp at a crawler; two and three zombies in reach with the sandbox option MultiHitZombies on and off (bat, sledgehammer); the endurance sweep for the Fitness gate (0.45 to 0.7, 3 swings each); the level crossing; a killing hit (10); 300 knife swings |
| pilot | `--label wpn3_pilot --script tests/oracle/weapons/wpn3_xp_pilot_suite.lua --lock-wait 21600 --seconds 3000` | the same with 3 swings each and 12 knife swings (5 minutes) |

Report: `python3 tests/oracle/weapons/wpn3_xp_report.py RUN --part xp|shove|stomp|multi|end|level|kill|kind2b|all`. Each swing is one `m1_swing` row with `xp0` and `xp1` (the level and the experience of Blunt, Axe, LongBlade, SmallBlade, SmallBlunt, Spear, Strength, Fitness before the click and after the swing's updates) and the `events` text (`name@update:arguments`: `hitzombie`, `hitchar`, `getdamage`, `zombiedead` with the zombie's inventory and worn-item counts, `addxp`, `levelperk`, `hitxp` with the weapon, D, the count, the last hit count, the endurance read in the event and the floor flag). The weapon's condition is set to its maximum before each swing so that nothing breaks. The experience gained over a series is read from the before and after rows; the amounts of the single awards from the `addxp` events.

## Round four (2026-11-22): the shove, the stomp, the knife close kill and the shove cells

WPN-PROBE-SHOVE-1: `shove_runs.lua` (blocks `shove`, `shovemulti`, `stomp`, `stompreach`, `stompedge`, `knife`, `geom`, `geomfine`, `geomlook`), four sessions of its own, each started like this (the guard first; `--lock-wait 21600` waits for the client lock when another run holds it):
`python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label LABEL --script SCRIPT --lock-wait 21600 --seconds 9000`

| Session | LABEL and SCRIPT (in `tests/oracle/weapons/`) | What it holds | Time |
|---|---|---|---|
| shove | `wpn4_shove` `wpn4_shove_suite.lua` | 1080 shoves of the real shove key at a standing zombie 0.8 tiles ahead: hands empty and the bat in both hands, Strength 0, 5 and 10, the zombie facing the player (100 each), across (40) and with its back turned (40); 40 shoves at three zombies with the sandbox option `MultiHitZombies` off and on | 45 min |
| geometry | `wpn4_geom` `wpn4_geom_suite.lua` | the 9 distances x 9 angles of `tests/oracle/player/combat_geometry.lua` twice with the real shove key (hands empty), then the cone's edge (0.6 to 1.3 tiles, 40 to 70 degrees, both sides of the facing, hands empty and the bat in the hands) and the reach (1.0 to 1.6 tiles at 0 and 30 degrees either side) | 20 min |
| stomp, knife | `wpn4_stomp_knife` `wpn4_stomp_knife_suite.lua` | 600 stomps at a crawler 0.5 tiles ahead (Strength 0, 5, 10; `Shoes_Black` and barefoot; both feet read before and after; god mode off); 198 stomps at a crawler 0.3 to 1.4 tiles away lying toward, away from and across the player; 1000 clicks with a kitchen knife (Small Blade 0) at a zombie 0.4 tiles ahead with no target, looking away and looking at the player, with 0, 1 and 2 zombies chasing from 5 to 7 tiles; the cone's two edges at 0.9 and 1.2 tiles with the look vector, the animation angle and the direction angle read (`geomlook`) | 70 min |
| extra | `wpn4_extra` `wpn4_extra_suite.lua` | the stomp's edges between the 0.1 steps of the reach block (96 stomps) | 6 min |
| pilot | `wpn4_pilot` `wpn4_shove_pilot_suite.lua` | every block with a few swings (its geometry rows predate the collision-moment columns) | 12 min |

Report: `python3 tests/oracle/weapons/wpn4_shove_report.py RUN [--part shove|model|multi|stomp|stompreach|knife|geom|edge|look|all] [--ours]` (RUN a folder of `.local/motion/` or `.local/golden/wpn_probes4/`, or the `mod_output.jsonl` of a partial run, or the scratch `Lua/pzr_motion_out.txt`). `--ours` adds the column of ours: for the shove cells the rule of `hit_list.rs` replicated in the report (a target is reached when its centre is nearer than 1.1 + 0.235 tiles and the cosine of its angle is at least the bare hands' MinAngle 0.5; it gives the 25 hits of `crates/plugins/simulation/animation/tests/shove_cells.rs`), for the damage number of a shove the roll of `swing_roll.rs`. Each swing is one `s4_shot` row: the events with their update offsets (`hitzombie` with the part and the weapon, `hitchar` with the damage argument), the zombie's state changes, its place along and across the aim line at fixed offsets from the collision moment, its health before, after and at the end, the endurance after the collision moment, the world sounds within 2.5 tiles, the right foot's wounds before and after, the player's place and facing and the zombie's place at the collision moment (`geom`), what the hands and the body hold afterwards, the number of chasers (`chase0`).

Method rules learned: the solo character starts in random clothes with shoes and socks (`Shoes_Strapped` and `Socks_Long` in one run, `Shoes_Random` and `Socks_Ankle` in another): the earlier "stomp with the hands empty" rows (round three) were shod; the barefoot cell takes the shoes and the socks off. A zombie set to a health of 1000 is held to 2 to 3.5 by its first hit (the earlier `lost` columns are void): the health is set to 1.0 here, a stomp takes at most 0.77 of it. Panic, stress, arm pain and stiffness are reset before every swing and the Strength level is set again before every shove (a shove gives Strength experience and the level would rise). God mode is on except in the stomp block (it could hide the foot's wound). The zombie is pushed a little by the player's body between the placing and the shove, so the geometry is read at the collision moment (the player's forward direction and both places), not as asked. A client in `--repl` mode started with `--debug` stops when a Lua error is thrown (the world froze for good): use script runs.

Ours (task WPN-10b, 2026-11-22): `crates/plugins/simulation/animation/tests/ours_shove_probe.rs` runs the scenes of `shove_runs.lua` through the scheduler and writes rows of the same `s4_shot` shape (shove, stomp, stompreach, knife and the 674 shove cells at the places the stock's zombies had): `PZR_OURS_PROBE_DIR=DIR [PZR_OURS_PROBE_BLOCKS=shove,stomp,stompreach,knife,geom] cargo test -p pz-animation --test ours_shove_probe -- --nocapture` (under the heavy lock, about 7 minutes), then `python3 tests/oracle/weapons/wpn4_shove_report.py DIR`. Ours has no real zombie in this probe (a stand-in target): the rows have no `checks` and the `trans` names the reaction the hit asked for (marked `trans_source`); the zombie's own slide and fall are in `crates/plugins/simulation/zombies/tests/shove_reaction.rs`. The report's `--ours` column of the cells is the same two-body-point rule as `hit_list.rs`.

## Round five (2026-11-22): the zombie's clothes and the armour in the roll

WPN-PROBE-ARMOUR-1: blocks `armplayer`, `armdress`, `armdressed`, `armnaked` of `melee_runs.lua`; `armour_read.lua` reads a zombie's garments through the public surface (the item visuals, each garment's getters and the visual's holes, the character's per-part defense call, the corpse's inventory after the inventory call). With `python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos` in front:

| Session | Command tail | What it holds | Time |
|---|---|---|---|
| full | `--label wpn5_armour --script tests/oracle/weapons/wpn5_armour_suite.lua --lock-wait 21600 --seconds 6000` | 12,000 fresh `Generic01` zombies (female chance 0) in batches of 20, each read at once and 10 updates later, with the inventory call; 100 bat swings at a dressed zombie (its ten factors read before the swing) and 100 at a zombie with every garment taken off; the solo character's worn items and the sandbox values | about 8 min |
| dressing only | `--label wpn5_dress --script tests/oracle/weapons/wpn5_armour_dress_suite.lua --lock-wait 21600 --seconds 3000` (`armOutfit` in the file names the outfit) | the 12,000 zombies only | about 3 min |
| pilot | `--label wpn5_pilot --script tests/oracle/weapons/wpn5_armour_pilot_suite.lua --lock-wait 21600 --seconds 1500` | 60 zombies, 4 swings of each kind | 2 min |

Report: `python3 tests/oracle/weapons/wpn5_armour_report.py RUN [RUN ...] [--part env|dress|spread|order|garments|swings|all] [--model N]` (RUN a folder of `.local/motion/` or `.local/golden/wpn_probes5/`; give all runs at once: the spread between sessions is the stock's noise, 2.4 to 5.7 times the chance spread inside one). Goldens: `.local/golden/wpn_probes5/` (two full and four dressing-only sessions).

Method rules learned: a zombie's worn-item list and inventory are empty at its creation (its drawn clothes are its item visuals); `clearWornItems` leaves the visuals, so a naked zombie needs the visuals, the worn list and the inventory emptied (`R.strip`), checked by the defense call reading 0; the garment's neck modifier is needed to rebuild the call's neck value; the solo character's start clothes (and so its shoes) are random per session.

