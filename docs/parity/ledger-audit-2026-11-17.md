# Ledger audit, 2026-11-17

Role: auditor (owner request: "the ledger under-reports what is built"). Evidence: the code in `crates/`, its tests, the parity runner, the stock goldens in `.local/golden/`, the roadmap and queue logs. The decompiled game was not opened, no stock client or server was started, nothing was committed. (The auditor's report text, saved here by the lead because the auditor could not write the file.)

## 1. Result

The owner was right in the gameplay areas and in the Lua API. Areas whose rows were kept by the harness authors (data, map, save, net) had not drifted. The cause: implementers quote spec rule ids (W1, PS3, TA40) in code and logs, and update the roadmap, queue and milestones, but not the ledger.

| Status | Before | After |
| --- | ---: | ---: |
| verified | 1264 | 1360 |
| implemented | 291 | 261 |
| partial | 79 | 104 |
| specified | 755 | 668 |
| source-only | 732 | 728 |
| unspecified | 109 | 109 |
| open | 3 | 3 |
| total | 3233 | 3233 |

166 rows edited in 22 files (96 to verified, 34 to implemented, 25 to partial, 11 notes only). Only the `status` and `notes` cells changed; each edited row has a note starting "2026-11-17 audit:" with evidence paths. No row was downgraded, added or dropped.

By area (changed areas only; built = verified + implemented + partial):

| Area | Rows | Verified before to after | Built before to after | Changed |
| --- | ---: | ---: | ---: | ---: |
| ui | 832 | 299 to 327 | 378 to 378 | 28 |
| render (camera rows) | 367 | 99 to 102 | 171 to 176 | 5 |
| characters | 228 | 118 to 120 | 124 to 137 | 15 |
| player | 138 | 32 to 37 | 47 to 57 | 11 |
| anim (notes) | 110 | 41 to 41 | 56 to 56 | 2 |
| zombies | 73 | 1 to 6 | 29 to 35 | 7 |
| world | 33 | 1 to 3 | 17 to 20 | 3 |
| inventory | 29 | 0 to 23 | 17 to 28 | 28 |
| lua-api | 25 | 0 to 4 | 2 to 13 | 11 |
| lua-vm | 21 | 0 to 3 | 19 to 20 | 4 |
| traits | 21 | 12 to 12 | 12 to 13 | 1 |
| world-objects | 21 | 10 to 10 | 12 to 13 | 1 |
| weather | 20 | 0 to 8 | 17 to 17 | 10 |
| loot | 13 | 1 to 5 | 8 to 8 | 4 |
| start | 13 | 8 to 8 | 9 to 10 | 1 |
| movement | 12 | 2 to 2 | 3 to 9 | 6 |
| combat | 10 | 7 to 7 | 7 to 9 | 2 |
| skills | 10 | 4 to 4 | 6 to 8 | 2 |
| pathfinding | 9 | 0 to 1 | 1 to 7 | 7 |
| clothing | 7 | 0 to 0 | 0 to 3 | 7 |
| time | 6 | 0 to 4 | 0 to 4 | 4 |
| climate | 3 | 0 to 2 | 0 to 3 | 3 |
| population | 3 | 0 to 1 | 1 to 1 | 1 |
| saves | 29 | 21 to 22 | 22 to 24 | 3 |
| **All** | **3233** | **1264 to 1360** | **1634 to 1725** | **166** |

All other areas unchanged (data 70/79, map 45/45, net 251/266, mp 103/103, save 21/22 to 22/24, items 27/28, body 12/15, sandbox 15/15, animals 7/14, vehicles 9/13, fire 3/7, power 5/6, fluids 5/5, chat 10/10, factions 7/7, pvp 8/8, farming 0/0, crafting 1/2, physics 0/0, mods 0/2, audio 4/15, unit_tests 0/0, weapons 0/3, noise 0/2).

## 2. What was run on 2026-11-17 (heavy lock, `-j 3`, goldens present)

- `TZ=America/New_York cargo test -p pz-climate`: 11 test binaries pass (natural climate 2,059 stock samples, weather periods 1,165 of 1,165, weather run, forecast, sky, snow and wet, starts, clock).
- `cargo test -p pz-items -p pz-actors -p pz-player -p pz-collision`: 823 pass, 0 fail. `-p pz-nav -p pz-world -p pz-zombies -p pz-vision`: 649 pass. `-p pz-lua`: pass. `-p pz-camera`: pass (incl. `oracle_replay` against golden camsuite3).
- `cargo test -p pz-lua-classes --test sim_time_lua --test sim_clothing_lua --test sim_items_lua --test sim_body_lua --test sim_move_lua --test sim_combat_lua --test sim_clothing_members_lua --test sim_finders_lua`: all agree with the stock goldens: time 466 of 466, clothing defense 234 and condition 59, items 1,199, body 670, move 374, combat config 60 and crit 70.
- `cargo test --release -p pz-sim-determinism`: `determinism` 5 of 5, `fights` 2 of 2, `mods` 16 of 17 (see 4.5).
- `python3 tests/oracle/items/check_s1.py` on our saved outputs of 2026-11-15: s1 items 251 rows, 1 difference (an error text); `s1_accept` 0 of 58; `s1_clothing_getters` 0 of 2,822; `s2_actions` 4 of 166 (float noise in two `maxTime`, one tick in a read time).
- `python3 tools/parity.py run ... --fresh`: 28 harnesses, 26 pass (nav_paths 8,384 rows, nav_map_paths, world_doors, save_roundtrip, tiles_companion, zombie_population 59 checks, zombie_senses, zombie_fight, 17 data and map harnesses), 2 fail (protocol_codec, xml_inherit); data_options passes; lua_api_surface fails; lua_boot_globals 0 real differences (exit 1 on stale expected entries); ui_input (45 rows), ui_credits, ui_events pass; ui_tree and ui_boot_main_menu fail.

The runner's pass cache is "stale" for every harness (the tree changed since), so notes name both the audit run and the last recorded pass.

## 3. Evidence and edits by area

Strict rule used: `verified` only for a golden comparison or harness of OUR code against the stock that passes.

- **Clothing (7 rows).** Code: `crates/plugins/simulation/items/src/logic/clothing_cover.rs`, `inventory/wear_rules.rs`, `worn.rs`, `worn_defense.rs`, `actors/src/logic/combat/zombie_wound.rs`. `sim.clothing.wear.001` implemented (17 tests in `slot_tests.rs`, `worn.*` 13 of 14 equal); `.protection.001` partial (defense 234/234 and condition 59/59 equal through `sim_clothing_lua`, getters 2,822 rows equal; holed part not built); `.hit.001` partial (wound kinds, stop chance; no ChanceToFall, no holing); holes, thermal, wet, weight checked, no code, stay specified. Make-up rows (`anim.materials.makeup.001-005`) were already `implemented`, correctly (frames 1.08 to 1.34 of the stock's changed pixels; dressing counts equal in `make_up_dressing.rs`); note added to `.002`. Gaps: the 10,712 W1 pairs never run on ours; holes and patches not built; `wear_stockpic` never run through the runner (manual run 2026-11-15 noted on `anim.assembly.clothes.001`).
- **Inventory.** The S1/S2 probe goldens are compared by `check_s1.py`, not a runner harness, so passes lived only in the queue log. `create.*`, `oncreate.001-008`, `container.001-005`, `food.moves`, `hands`, `attached`, `drop`, `transfer.001/.002`, `pane` to verified (23); `worn.001` implemented (one error text differs); `find.001`, `events.001` partial; `oncreate.009/.010` stay implemented. In `player.tsv`: timed action engine, queue, equipwear, floor verified; transfer, consume implemented; hotbar partial.
- **Crafting, items.** No change (no craft or evolved executor in `crates/`; items already 27 verified; `sim_items_lua` and `pz-items` pass).
- **Skills.** `levels.001` implemented; `xp.003` partial (multiplier entry 140 of 140 equal). Case files perkboost, perkmods, traitmods, traitcap, traitstate, climbpen, exercise, levels are not run on ours. **Traits.** `capacity.001` implemented; the rest needs a trait-by-trait map.
- **Body.** No change (wounds, temperature, sleep not built). **Movement.** speeds, enginetable, update, turn, terrain implemented (player tests against camsuite3, rose runs, stock turn logs, wall stops pass); injury partial. `player_motion` and `locomotion_matrix` have no pass, so nothing became verified.
- **Climate, time, weather.** `sim.clock.*` (4) and `sim.world.time.001` verified (`sim_time_lua` 466/466); `sim.climate.natural.001`, `.weather.001`, `sim.world.weather.001` verified; 8 `sim.weather.*` rows to verified (front, period, stages, precip, channels, forecast, fog, viewdist); `climate.channels` implemented; `sim.world.climate.001` partial (night colours wait for the moon table, D283). `colour.001`, `snow.001` stay implemented. Season values are fitted (noted).
- **World objects, farming, fluids, power, sandbox.** `sim.doors.keys.001` implemented. Farming, fire, power have no engine code. Others unchanged.
- **Characters, player.** 13 `characters.tsv` rows to implemented (creation order, zombie-free spawn, toggle-to-sprint, sprint rules, wet ground, tree factor, slow timer, turn clips, corner rule, widths, separation, walk-to); `sim.action.move.001/.stop.001` verified (`action_motion.rs` equals the stock rows, log 2026-11-16); `interaction.tapHold.001` verified. The 50 `creation.traits.*` rows and `player.states/combat.*` not individually checked.
- **Loot, start, save, path finding, combat.** Loot `container/lists/options/state` verified (294 of 294 pairs, 13 variants, 946 and 9,021 statistics, `state` fitted). Path finding `paths.001` verified (`oracle_routes`, nav_paths, nav_map_paths pass), three implemented, three partial. `save.world.load.sp.001` verified (the stock's own Continue loaded our folder, 2026-11-16), `save.layout.sp.001` partial, `start.chunks`, `start.save.first` implemented. Combat `melee.001`, `firearm.001` partial.
- **Lua API, VM, camera, zombies, ui.** Lua API `statics`, `globals`, `events`, `hooks` verified by fresh runs; `surface.001` implemented (harness fails by one member); `boot.001` partial. Lua VM `format.fixed-general`, `coroutine.working/.breaking` verified against the stock's recorded tables; `math.results` partial; 5 `lua.bridge.*` partial. Camera 3 verified by the `camsuite3` replay. Zombies: `pop.uniform/.zombiesoption/.look/.horde/.loadedarea` and `sim.population.spawn.001` verified (fresh `zombie_population`, 59 checks), `pop.indoor` partial. UI: 21 `ui.input.*`, 5 `ui.tree.*`, 2 `ui.credits.*` verified.

## 4. Differences found (not fixed; queued in `docs/plans/agent-queue.md`, "LEDGER-AUDIT"), ranked by what breaks first

1. **`lua_api_surface` fails (LUA-SURFACE-GETID).** `AttachedLocationGroup` has an extra method `getId` in ours (12 against the stock's 11), `crates/plugins/runtime/lua_classes/src/versions/b42_22_0_e013dbb529/zombie/characters/AttachedItems/AttachedLocationGroup.rs` line 32 (S1.4, 2026-11-12). Green 2026-11-06, last pass 2026-11-11. Confirm: `python3 tools/parity.py run lua_api_surface --fresh`.
2. **`protocol_codec` fails (PROTOCOL-CODEC-RED).** 37 differences in `s2c:129`, `s2c:191`, `s2c:193`, `c2s:297`: Python decodes fully, Rust none or partial (s2c:129: 54 packets full against 0). Last pass 2026-11-08; every verified `net.packet.*` row rests on it. Cause not found.
3. **`ui_tree`, `ui_boot_main_menu` fail (UI-MENU-TREE-DIFF).** Menu tree stops agreeing at element 30 of 863 (an `ISLabel` visible in the stock, hidden in ours); global `BeardStyles` 7 entries in ours, 6 in the stock. The 33 per-row verdicts of ui_tree all equal the stock's.
4. **`xml_inherit` fails (XML-INHERIT-RED).** 27 files of `animsets/player-vehicle/actions/` (RackHandgun.xml and others): error in the reference tool, resolved by our reader. Passed 2026-11-08.
5. **`crates/apps/sim-determinism/tests/mods.rs:415` fails (DET-MODS-TEST).** Expects the pair `apply_goal_changes`, `choose_actions`, gets `start_wanders` (ZOMBIE-MOVE added it): stale expectation, not a determinism break (`determinism` 5 of 5 passes).
6. `lua_boot_globals` exits 1 on four stale entries of its local expected list (SCampfireSystem, SFeedingTroughSystem, SRainBarrelSystem, STrapSystem) in `.local/lua-api/expected/lua_boot_globals.txt`.
7. Known, unchanged: `player_motion`, `locomotion_matrix`, `render_scene` no pass; `mods_load_baseline`, `wear_stockpic` never run; 141 moveable names differ in `s1_snapshot`.

## 5. Claims that are wrong or stale

- **Ledger rows claiming more than the code (reported, not downgraded).** `verified` also means "the stock was measured and our Python spec model equals it". README counts those as "built". No engine behaviour found for verified rows in: animals 7 (crate is a 4-line stub), fire 3, power 5, vehicles 9 (205 lines), crafting 1; probably chat 10, factions 7, pvp 8 (needs check). About 50 rows. The 103 `mp` rows are stock captures with no live replication in ours (milestone L3 missing). `traits.effects.*` (11) are spec-model checks.
- **Stale evidence.** 19 rows cite `attic/crates-v0/...` (`grep -n "attic/crates-v0" spec/ledger/*.tsv`). Notes saying "stays specified until the harness ..." on rows since built (`lua.bridge.*`, `sim.clothing.*`). Harness names that are not folders of `tools/parity/` (`sim_clothing`, `sim_skills`, `sim_decay`, `sim_loot`, `lua_bridge`, `inventory_slots`). `docs/parity/ledger.md` does not list `partial` and `source-only`.
- **README (fixed).** "Lua mods work as in the original" was wrong (milestone A4 not built, `mods_load_baseline` never ran); the saves line now says what comes back and that chunk files are not written; "Not there yet" now names the debug-mode test zombie, the body, crafting, farming, HUD, world map, multiplayer = replay stub; "Verified" now says the compared side can be the spec model.
- **Milestones (fixed, dated).** A6 said the stock's load of our folder fails; the stock's Continue loads it since 2026-11-16. A8 determinism `[ ]` to `[~]`. Counts: 17 done, 36 partial, 42 missing. Flagged, not changed: D1 is `[x]` although the motion harnesses have no pass.
- **Checklist (fixed, dated).** The "Have" lines of 1.7 and 1.13 quoted "4 specified" and old counts.

## 6. Needs check (left as is)

- `sim.player.creation.traits.*` (50), `.points`, `.traitlists`, `.random`, `.appearance.001`, `.clothing.001`: code exists in pieces, no row-to-test map.
- `sim.player.loco.*` not edited, `player.states.*`, `player.traversal.*`: motion harnesses have no pass.
- `ui.draw.*`, `ui.text.*`, `ui.font.*`, `ui.clip.*`, `ui.tree.clip.001/.draw.002/.maxdraw.001` (harness ui_draw, ui_text): need a pz-client release build, not run; also ui_flow, ui_options, ui_scroll.
- `ui` verified by Python checkers (~270), `render` (76), `anim` (30): stock against spec model.
- `net` 190 verified rest on the failing `protocol_codec`.
- `zombies.tsv` rest, `weapons.tsv`, `noise.tsv`, `anim.tsv`: other agents were editing.
- `sim.loot.corpse/.load/.zombie`, `sim.world.container.*`, `sim.world.floor.*`; `lua.vm.*` implemented rows not moved; `lua.api.signatures.001`; `sim.skills.perkmods/.effects.002`; the 19 `attic/` rows.

## 7. Proposal to stop the drift (propose only)

1. A `ledger:` tag, one line with the row id, in the doc comment or above the test that makes the claim (`// ledger: sim.weather.front.001`).
2. `tools/check_ledger.py` (read-only, no build): (a) tags naming unknown ids fail; (b) rows below `implemented` that a tag names (code exists, row not moved) warn; (c) `verified` or `implemented` rows that no tag and no `tools/parity/` folder back warn; (d) `--changed`: the rows named by files changed in the working tree, for the finish step. Run it in `cargo xtask` beside `check_tags.py`.
3. Wrap the probe checkers as `tools/parity/` folders (model: `sim_items_lua`): `check_s1.py` sets, `check_oncreate.py`, and the pz-climate, pz-player, pz-camera golden tests, so passes are recorded.
4. Finish step in `.claude/skills/implementer/SKILL.md` and the `AGENTS.md` finish list: "move the rows your change touches: `implemented` with a code path and a test, `verified` only with a golden comparison and its run, dated note; name the rows in the roadmap entry".
5. Owner decision: split `verified` into `verified` (our code against the stock) and `spec-verified` (our spec model against the stock); the README "Built" column counts only the first. About 50 rows would move.

## 8. Where the open items went

Queue (`docs/plans/agent-queue.md`, "LEDGER-AUDIT"): LUA-SURFACE-GETID, PROTOCOL-CODEC-RED, XML-INHERIT-RED, UI-MENU-TREE-DIFF, DET-MODS-TEST, S1-HARNESS-WRAP, LEDGER-CHECK-TOOL, LEDGER-FINISH-STEPS, LEDGER-AUDIT-2 (the needs-check list), plus "Needs owner review" (split of `verified`, where the ledger update is done; recommendation: split, tool plus finish step). Questions: `spec/QUESTIONS.md` "Ledger audit 2026-11-17" (9 items). Roadmap: log entry of 2026-11-17 (auditor).
