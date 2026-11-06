# Agent queue (written 2026-11-04, for the restart after the owner's weekly usage limit)

Each entry is a task for one fresh agent. Start at most 3 to 4 at once (owner's limit). Every brief must say: role and
track, what to read (AGENTS.md, docs/clean-room.md, the role skill, the files named), a timeout on every command, never
wait more than 10 minutes, write results and a dated roadmap entry after each item, kill own processes by exact PID, and
the gates: rustfmt on own files only, clippy --workspace --all-targets -D warnings, cargo test --workspace, cargo xtask
check-deps and check-tree, python3 tools/parity.py run. Implementers never read ../pzr-reference or the shipped Lua.
Agents running when the limit hits are cut off: check their last roadmap entry first.

## First: state check after the pause

1. `cargo xtask check-deps`, `check-tree`, `cargo clippy --workspace --all-targets -- -D warnings`, `python3 tools/parity.py run`.
2. Kill leftover oracle Java, gamescope and screens.py processes by exact PID after checking they are not live agents; remove
   `.local/client.lock` only if its pid is dead.
3. `git status`: commit a checkpoint if the owner wants one (the owner commits).
4. Read the last 20 roadmap entries for what the cut-off agents (erosion wiring, settings crate, client-items spec writer)
   finished.

## Ready now (briefs in the roadmap entries named)

| Task | Role | Depends on | Notes |
|---|---|---|---|
| Finish or redo erosion wiring into the render world loader | implementer | erosion crate (done) | roadmap 2026-11-04 "Wire exact erosion"; replaces the hash grass overlays; vegetation scenes in render_scene |
| `pz-settings` wiring (the crate itself is DONE 2026-11-04) | implementer | none | wire quirk-spawn-last-point (faithful.sim.spawn, server-wide), quirk-erosion-plant-picture-cycle (faithful.render.erosion, client-local), fix-final-pass-filter (faithful.render.sampling, client-local, restart) into the owning crates, force `faithful` in the parity harnesses; per-switch default for Q008; registry version in the settings file; Engine page and join handshake later |
| Render: stack offsets, translucent late pass, then cutaway walls (spec/render/cutaway.md is ready: C1 to C16 rules, checker check_cutaway.py reproduces the flags: 356 of 356 inside, 540 of 540 outside) | implementer | erosion wiring done (same crates); cutaways need the client-items spec | stack offset 2h px (phone, lamps, TVs 6 px), translucent late pass (reconcile with the larger-x stencil rule), tile and container overlays, 14 missing attached sprites, floor items, west doors after R-doormodel; interior scenes into render_scene; 0.5 px placement tolerance for every listed object |
| Client-items spec writer: DONE for cutaway walls (cutaway.md C1 to C16), vision (partly), characters (source only), textures; REMAINING | spec writer | client lock | per-object isOpen in the client mod and a vision rerun, Li2 edge gradient, R-chardepth test on rend-g2/fresh-order, tree fade, zoom filter, night and dusk (blocked: R-night), animation sets X5/X6 (needs a scratch animation-set mod and client run), R-cutaway-pixels, R-cutaway-outline, peek-through-window C8 |
| Fog of war implementer | implementer | line-of-sight spec | cone, circle, flags, edge gradient, seen memory in the shared render crate, compared exactly with the visibility rows |
| Dwell warm-up goldens (partly done: `dwell-*` runs exist; `dwell-zoom` rerun) | spec writer | client lock | black share per scene; report |
| `fix-sprite-strays` scan and patch | implementer | settings crate | detect depth-picture holes (Q070: hole is alpha 0 in the depth picture), default on in faithful-cosmetic. Owner 2026-11-04: also cover Q082, the wall pixels showing through the eave above the `r_doorway` window (first measure per pixel whether the stock has them; if it does not, it is our bug, not a setting) |
| Step 4.4 remaining moves and the render `build.rs` split | implementer | nothing urgent | cleanup backlog; only when a trigger fires. The `WorldView` part of this row, and the map chunk objects move, are now steps W1 to W9 below (design: `docs/design/world.md`) |

| Characterise the original's edge, shadow and sub-pixel sampling and build the faithful setting (Q081) | spec writer, then implementer | `pz-settings` wiring | measure per-pixel what the stock does at sprite edges (alpha blending: premultiplied or straight, edge pixel rounding), at shadows and where sprites overlap; specify it; implement it as the `faithful.render.sampling` setting so the parity heatmaps match, while the current cleaner result stays the default (`faithful-cosmetic`) as `fix-sampling-quality`; the faithful setting must make heatmaps near-black at edges |

| Fix R-treebush (tree and bush order) | spec writer, then implementer | none | two cases: `r_tree_far` and the small spruce in `r_ero_b` against `ero-e0` (crops in `.local/renders/notes/`, question in spec/QUESTIONS.md); determine the winning rule between tree and bush sprites (list place, depth key, late foliage pass), implement, add the spruce regression check |

## Research, later (owner: not now)

- Night, dusk, moonlight, weather, indoor light, light sources: spec writer with a server-time scenario (see roadmap
  2026-11-04 "night and light research"); implementation after cutaway walls and fog of war.
- Sim: the first rule areas (items, containers, body stats, skills) with the bot and the scenario generator
  (docs/parity/sim-coverage.md); `pz-world` with the chunk arena (docs/design/architecture.md); Lua binding (M4).
- Protocol breadth: more packet types by driving the bot (chat, vehicle enter, container transfer, hits, body damage,
  attack, loot), vehicle and combat ownership, hosted-server rate.
- R-doormodel (west doors are brighter than their sprite), R-tieorder (y-step ties), R-translucent-chunks, R-items-order.

## Owner notes to keep (written 2026-11-04 so they survive the pause)

- Renderer look: the owner prefers our cleaner edges, shadows and sub-pixel sampling to the original's; keep them as the player
  default (`faithful-cosmetic`), reproduce the original's only in `faithful` for heatmaps (Q081). Reference scene: `r_ero_c`
  against `ero-e0` (ignore the fence and barn); differences sit on edges of tufts, plants, ground cover and the tree canopy.
- Visible defects matter, invisible sub-pixel shifts do not; a 2 to 6 pixel difference is large. Stack offsets (phone, lamps
  2 px, TVs 6 px) and the cutaway walls are the biggest interior differences.
- Doors: west doors are brighter in stock than their sprite (R-doormodel, Q076); the owner thinks ours (darker) looks right: decide
  after the cause is known (faithful core rule or introduced quirk).
- Fence and barn in `r_doorway` and `r_ero_c`: fog of war and building transparency, ignore until cutaways and fog of war exist.
- Foliage objects are exact; the season tint of the frame (R-seasonlight) needs climate and light work.
- No aliases for profiles or namespaces; the player default profile is `faithful-cosmetic`; parity harnesses force `faithful`.
- Agent limits: 3 at once, 4 if not all heavy; spec and correctness before refactors; thoroughness over speed; everything faithful.
- Do not commit anything; the owner commits.

## Research rules for every future agent (owner, 2026-11-04)

- **Facts, not assumptions.** The game has been out a long time and the pinned build changed a lot (see `docs/versioning.md`). Anything an
  agent "knows" about Project Zomboid from memory, the wiki, older builds, other games or earlier project notes is a hypothesis until
  checked against the pinned build. Do not write a spec rule from memory.
- **Check order for every claim:** (1) the oracle on the pinned build (measure it); (2) the pinned install's data files (scripts, Lua,
  XML, maps, textures); (3) for spec writers and Track P authors, the decompiled source of the pinned build (class E), which is
  available for exactly this reason: read it to find the actual rule, then reproduce the numbers with the oracle where it can;
  (4) public docs and patch notes only as pointers to where to look, never as the answer.
- **Finer grain.** Research in small questions with a recorded answer each (what exactly happens, for which inputs, with which
  numbers), not broad areas; one claim per spec rule with its source line (oracle run id, file, or "class E read, source only").
  Where earlier agents or the assistant wrote a general statement (for example "doors work like X", "trees fade like Y"), re-derive
  it for the pin before relying on it; mark rules whose provenance is only a belief as `unconfirmed` in the spec, never silently
  as fact.
- **Version awareness.** The pin is a prerelease with many recent changes (ladders, forced entry, damage server-side, depth maps,
  vegetation seasons, item fading, sorting). If a rule touches one of those areas, say so and check it first.
- **Record the surprises.** When the pinned build contradicts what an agent expected, write it down (the registry or QUESTIONS) with
  the evidence, so later agents do not repeat the assumption.

## Multithreading decision spike (owner wants true multithreading; queue before `pz-world` and the Lua handle shape are built)

Implementer, Track C, small: the benchmark described in `docs/design/architecture.md`, "True multithreading: region-parallel simulation"
(one World with parallel phases against region-sharded Worlds with mailboxes, 1 to 32 threads, quiet and loaded, both chiplets, migration
and handle indirection cost), result recorded in that section and in `docs/plans/spikes/entity-store.md`; plus an oracle question for a
spec writer: which native subsystems of the original run on their own threads. Do it before `pz-world`, the chunk arena integration and
the Lua handle format are fixed.

Done 2026-11-04 (implementer): benchmark, handle change and decision recorded; see the log in `docs/plans/roadmap.md` and `docs/plans/spikes/entity-store.md`, "Region sharding and the migration-safe handle". The oracle question (which native subsystems run on their own threads) is still open for a spec writer.

Update (2026-11-04, owner): the multithreading spike above now decides only the HANDLE SHAPE (it must survive migration, as insurance) and measures the
extension's potential; the baseline is built as threaded as the original. Add a spec-writer item first: thread dump of the running stock
client and server (thread names, busy time, what each does) into `docs/design/native-subsystems.md`, so the baseline copies the original's layout.

## Top 20 harness tasks (from the harness backlog, 2026-11-05)

Source: [harness-backlog](../parity/harness-backlog.md) (all counts have their sources there). Gate "now" = no other task first; "after sim spec" = wait for the sim series'
sub-items 2 (items and containers) and 3 (body stats and skills) in `spec/sim/`, because those tasks are their entity-case extensions. Every brief: role spec writer or harness author,
Track C output, read the role skill, `spec/sim/oracle-capabilities.md` and `scenario-format.md` for server probes, timeouts on every command, one server at a time, kill own processes by exact PID,
write the golden under `.local/golden/`, a spec or checker, ledger rows (`spec/ledger/backlog.tsv` has the planned ids), a dated roadmap entry.

1. HB-01 `api_surface_dump` (now, S/M): promote `.local/bridge/pzr_backlog_api.lua` to scenario `api_dump` (1,044 classes, 850 global functions, static fields, debug-mode signatures), twice identical; spec `spec/lua-api/surface.md`.
2. HB-03 `lua_boot_globals` (now, S): record every global name and kind after the shipped Lua boots on the server (2,344) and resolve the 273 data callback names; the engine mate is step 6.3.
3. HB-06 `mods_load_baseline` (DONE 2026-11-05, oracle side; engine side step 6.4; follow-up HB-54): load each of the 233 Workshop items on the stock server (symlink farm, never copy), record load success and Lua error counts into a local tsv.
4. HB-10 `craft_run` (now, M): after a spec-writer pass on the craft executor's Lua-visible entry points, perform 180 of the 1,167 recipes (23 categories x 6, 40 buildables) and record consumed items, outputs, XP, time, tool wear.
5. HB-22 `loot_distribution` (now, M): `world_region` over the same box with 10 seeds; per-item rates by (room, container) for 300 of the 2,566 distributions; answer question `sim.items.loot.001`.
6. HB-27 `population_spawn` (now, M): with the bot, count zombies per chunk and outfit mix at 10 places for the 6 Zombies values x 2 Distribution values and the 75 zone definitions.
7. HB-16 `stat_dynamics` (after sim body spec, S): 29 stats x 6 activities x multiplier, driver update loops; `tests/sim/gen_body.py`.
8. HB-07 `food_eat` (after sim items spec, S): 722 foods eaten at 1/4, 1/2, all, deltas of the stats and nutrition counters; `tests/sim/gen_food.py`.
9. HB-13 `perk_xp` (after sim skills spec, S): first try the global `addXp(player, perk, amount)` (question `sim.oracle.addxp.001`), then XP per level for 42 perks and the gains under 97 traits and 25 professions.
10. HB-15 `moodle_thresholds` (after sim body spec, S): sweep the stat behind each of about 20 moodles in 0.005 steps and record every level change.
11. HB-08 `food_spoil_cook` (after sim items spec, S): 497 perishables x 5 ages x room, fridge, freezer by setting the world clock; 256 cook and burn thresholds.
12. HB-09 `clothing_protection` (after sim body spec, S): wear each of 1,395 clothing items at 3 conditions, record protection per body part, insulation, wind and water resistance.
13. HB-05 `mods_real_layout` (now, S): add the 233 Workshop items as set `real` to `tools/parity/data_mods/cases.tsv` and compare the engine's ids, availability, version folders and require chains with the oracle.
14. HB-02 `events_dump` (now, M): register a handler on all 267 events during a bot session, record argument count and kinds and firing order; list the 63 events nothing subscribes to.
15. HB-11 `evolved_run` (now, S): 5 added items per evolved recipe (315 of 6,881 entries), the resulting food values; closes `gameplay.cooking.evolved.001`.
16. HB-19 `climate_channels` (now, M): first two runs with one seed and one with another to decide exact versus statistical, then 16 channels x 12 months x 4 hours x 3 temperature settings.
17. HB-20 `time_options` (now, S): the 5 time options and start options against the game clock; exact.
18. HB-43 `move_speeds` (client lock, M): walk, run, sprint, sneak, crawl, climb speeds with load and injury from the stock client (`tools/oracle/client_rates.py`); the first number the Walk milestone needs.
19. HB-04 `source_only_confirm` (now, S per spec): invented-mod experiments for the "source only" rules of craft-recipes (22 lines) and fluids (9) first, then item-derived-properties, vehicles, character-definitions.
20. HB-53 `sim_determinism` (now, S, implementer): engine-only harness: same seed same result for 1, 4, 8 workers, 10 and 60 ticks per second within noise, a border case; `tools/parity/sim_determinism`.


## Constants census and `Tunables` refactor (owner, 2026-11-04; the constants are not only body rates)

| Task | Role | Needs | Notes |
|---|---|---|---|
| Constants census of the shipped Lua tables (DONE 2026-11-05 server side: 454 Lua tables, 65 with numbers, no engine read found outside `ZomboidGlobals` in the specified areas; open: systems without a harness, client tables, noisy families; `spec/sim/tunable-constants.md` C1 to C6, QUESTIONS `sim.constants.census.002`) | spec writer | stock server, the probe answer of `sim.body.constants.001` | dump every global Lua table with numeric leaves (name, keys, values, count) from the stock server; split into tables the engine reads at run time (probe by change and observe, for the areas already specified) and tables only Lua reads; goldens in `.local/golden/`, counts and rules in `spec/sim/tunable-constants.md` |
| `Tunables` structs and Lua-backed loading | implementer | the census and `pz-lua-api` | move `pz-actors` and `pz-items` rule constants into `tunables.rs` per `docs/dev/conventions.md`, fill Lua-backed fields from the tables with the measured timing; harnesses must stay green (`sim_items`, `sim_body`) |
| Tuning settings for engine-side constants | implementer | `pz-settings` wiring, `Tunables` | the owner's idea ("Tuning constants" in `docs/design/engine-settings.md`): server-wide overrides in their own namespace, off by default |

| Cut-away picture fixes (owner 2026-11-04: transparency too far out, house corners visible, window and door walls fading with the object instead of whole) | implementer | the cut-away spec writer's rules C17+ and checks; render round 2 done | fix in `crates/render-*` against `check_cutaway.py` alpha-per-piece targets; scenes cut-g*, int-g*, indoor-full |

| Measure the original's Lua interpreter on the step 2.7 workloads | spec writer / harness author | stock server, `docs/plans/spikes/lua-pertick.md` | owner expects ours to be well over 5x faster than the original's implementation even when slower than stock LuaJIT; never measured ("Kahlua was not measured"); report time and memory per workload, original against our patched LuaJIT; write the result into `docs/performance/parity-cost.md` |


## Remove duplicated helpers (owner, 2026-11-04)

Survey (coordinator, 2026-11-04; counts from `grep`, rerun before starting): Rust: two hand-rolled JSON writers
(`crates/probe-kit/src/json.rs` 34 lines, `crates/lua-api/src/probe/json.rs` 63 lines) next to `serde_json` in the workspace;
`write_json` and `json_text`/`json_lines` helpers in `crates/render-vanilla/examples/offscreen/shot_run.rs`,
`crates/world/examples/world_map_probe/map_basements.rs` (was `crates/data/examples/probe/`), `crates/actors/tests/sim_cases/golden.rs`; probe examples that build JSON lines with
`format!` braces (`crates/world/examples/world_map_probe/spawn_draw.rs`, `extras_zones.rs`, `crates/assets/examples/probe/texturepacks.rs`,
`crates/save/tests/golden_roundtrip.rs`); four copies of `repo_root` (`probe-kit`, `assets` probe, `render-vanilla` offscreen options,
`xtask`) and local `.local/config.toml` parsing in about nine places; a `sha256_hex` in `render-shared` and another hash use in the
assets probe. Python: about 138 files under `tools/` and `tests/` define their own repository root, 129 read JSON, `read_jsonl` is
defined in several compare scripts, 10 use `hashlib.sha256` directly. Kept on purpose: `crates/data/src/json.rs` (the
game's lenient reader, not a duplicate).

| Task | Role | Needs | Notes |
|---|---|---|---|
| Rust: JSON with `serde_json` everywhere, one `repo_root`/config/hash helper in `pz-probe-kit` | implementer | DONE 2026-11-04; the rows under "Left" DONE 2026-11-05 except (3) | `pz-probe-kit` has `ordered::Json` (probe lines, written by `serde_json`, field order kept), `files` (`read_json_lines`, `write_json_pretty`), `config` and `dump`; `json.rs` of the kit and of `pz-lua-api` are gone (`pz-lua-api` writes structs with `#[derive(Serialize)]`, `src/probe/lines.rs`); `pz_core::hash::sha256_hex` is the one hash helper (assets probe and `pz-erosion` use it). Probe outputs byte-identical before and after (see the roadmap log). **Left:** (1) DONE 2026-11-05 (owner approved the `pz-core` route: `pz_core::local_config` holds `repo_root` and `oracle_install`; the example calls it, only its three-line `write_json` over `serde_json` stays; formerly: `crates/render-vanilla/examples/offscreen` kept its own `repo_root`, `oracle_install` and `write_json` because the rule "`pz-render-vanilla` depends only on `pz-render-shared`" (`xtask/src/allowed.rs`, test `vanilla_view_may_depend_only_on_shared`) forbids the kit; owner decision needed: allow `pz-probe-kit` there as a dev-dependency, or move the three helpers into `pz-render-shared`); (2) DONE 2026-11-05: `pz-render-shared` re-exports `pz_core::hash::sha256_hex` (`src/output.rs`; `pz-core` added to its row and manifest, its `sha2` dependency dropped); (2b) DONE 2026-11-05 (`pz-client` calls `pz_core::local_config`, `pz-core` is in its row; formerly: `pz-client` kept its own `repo_root` and `[install] oracle` lookup in `src/options.rs` (a runtime crate; the kit is dev-only and not in its row): owner decision needed together with (1), for example a small `pz-core` module for the repository root and the config lookup that the kit, the client and the offscreen example all call (the kit's row is `[]` today, so it would need `pz-core`)); (3) `xtask` keeps its own `repo_root` (no workspace dependencies allowed) |
| Python: `tools/pzlib/` shared package, convert the 138 scripts | implementer | no parity run in flight; run `python3 tools/parity.py run` fully before and after | only mechanical edits; keep each script's behaviour; add `tests/test_pzlib.py`; do it in two or three batches by directory so a failure is easy to find |

| Cut-away picture fixes, ready to start when render round 2 releases `crates/render-*` | implementer | rules C17 to C25 in `spec/render/cutaway.md`, `check_cutaway.py --pieces` and `--pictures`, crops in `.local/renders/cutaway_bugs/` | order by pixels: window wall pieces C17 (272,566 differing pixels), door pieces C18 (175,842), extra cut squares C24a (needs real line-of-sight flags; fence in `r_cut_off_3`), alpha-0 objects C22 (rugs, lamp glows), double-door frames C19, corner posts C21, curtains C23; targets: mean differing share at most 0.10 per rule; furniture near the player fading to 0.66 (C14) is NOT applied by us and must be (owner 2026-11-04, `r_cut_off_3` folding table: the stock draws it translucent so the floor tiles show through, ours opaque white; the fold seam is in both, fainter in the stock; the earlier wording 'not applied by design' was wrong: 35 objects, 17,528 pixels in `r_cut_a_2` alone); add C14 to the checker targets; the world gap (row y 9378 of house_a, floor items) belongs to the world loader |

Owner example for rule C22 (2026-11-04): in `r_cut_off_3` (stock `cut-g2`, ours `render_scene_cut`) a glowing yellow lamp rectangle shows on the wall beside the water cooler (frame about x 130 to 150, y 340 to 380) in ours and not in the stock: the lamp's own alpha is 0 on a cut wall, and ours still draws its light glow. The glow must follow the lamp's alpha (no glow when the lamp is not drawn); check whether the light it casts onto the floor goes with it.

| Apply the world seed's basement placement and access stamps when the world is built (owner 2026-11-04: it is world generation, not rendering; the row y 9378, x 10694 to 10698 of house_a is the stairs into the basement, the above-ground access stamp) | implementer | `pz-data-maps` basements and `pz-world` (exact placement from the seed text, stamps, saved placement, stamping into new chunks: B1 to B9 of `spec/data/map-extras.md`), the world layer (`pz-world`, still a placeholder) | the world seed must reach the world builder: golden scenes were captured on seed `pzr` (`meta.json` of the screen runs), and for that seed the oracle run E51 (`.local/golden/map_basements/20261104T035616Z-d8d6c8`) has a basement building at (10691, 9378) to (10700, 9385), level -1, under house_a, so the stairs are expected there; another seed may not have them. `render-shared` has no seed and no basement code today (checked): it reads the map files directly, so the frames never show seed-dependent stairs. Put the placement in the world builder and let the render world source take a built world (or a seed parameter in `render_scene`/scene files, default the golden seed); the renderer only draws what the world holds. Then the hall room (10694, 9378) should give the 25 missing outside cut-away flags (515 of 540 now); check `render_scene` and `check_cutaway.py` after; first confirm with the crop `.local/renders/cutaway_bugs/world_missing_back_wall_row_r_cut_a_1_10696_9378.png` (stairwell enclosure: wooden walls, back door, lamp) Superseded in detail by steps W1 to W6 of the world design (`docs/design/world.md`, section 5): the same task, ordered, with the render seam split out. |

## Decided 2026-11-04 (owner): world builder and vision (queue, in order)

| Task | Role | Needs | Notes |
|---|---|---|---|
| W0 DONE 2026-11-04 (baseline `.local/engine/world_gate/baseline-a`, run `capture NAME`, `compare A B`, `twice NAME`, `--self-test`) world gate: `tools/parity/render_scene/world_gate.py` (`capture`, `compare`) over the render_scene probes, comparing PNG hashes and `*.squares.json` byte for byte; baseline captured before any step | harness author | nothing | tools only, no `crates/`; two captures of the unchanged tree must compare identical (use `--software`); design: `docs/design/world.md` section 5 |
| W1 DONE 2026-11-04 (the `pz-vision` allowed row waits for the task that creates the crate: `check-deps` fails on a row without a crate) vocabulary: `WorldSeed` (core); `pz-world` types, `SquareFlags`, `TileCatalog`, `WorldView`, `WorldLoad`, `FlatWorld` test double; `pz-save` drops `pz-sim`; allowed rows edited with the architecture rows | implementer (Track C) | design `docs/design/world.md`; none running in `crates/world`, `crates/core`, `crates/save` | edits `crates/core`, `crates/world`, `crates/save/Cargo.toml`, `xtask/src/allowed.rs`, architecture rows; no render file. Unblocks the vision implementer (tests on `FlatWorld`) |
| W2 DONE 2026-11-04 (erosion and exterior code copied into `pz-world`, render-shared keeps its copies until W3; differential test is `crates/world/tests/world_parity.rs`, reading the gate's squares files; measurements in `world.md` section 8) build: `WorldBuilder`, `WorldRecipe`, `WorldMap` over the existing `pz-data` calls (now `pz-data-maps`); erosion setup and exterior rule move in from render-shared (re-exported there); attached-sprite count probe; differential test against `WorldSource` | implementer | W1 | edits `crates/world`; render-shared only gets re-exports and one new test file, so it may run next to render round 3 |
| Render round 3 (existing row, cut-away fixes) | implementer | W0 to W2 may run first or alongside | owns `crates/render-*` until it releases them |
| W3 to W5 DONE 2026-11-05 (one change for W3 and W4: `RenderWorld` is a set of borrows over `&dyn WorldView`, the world is loaded by the harness; W4b ascending chunk order, gate differences only `d_plants` numbers of April and October; W5 `--seed`, sidecar `seed`, `compare.py` refuses a wrong seed, probes pass `--seed pzr`, probe `render_scene_seed_other` against `ero-e4`; details `docs/design/world.md` deviation 13) W3 render reads the view (`WorldSource` becomes `RenderWorld` over a `WorldMap`), W4 loading leaves render (`ensure_area` in the harness, builders take `&dyn WorldView`), W4b fixed chunk order (gate difference confined to April and October plant pictures), W5 seed plumbing (`--seed`, sidecar `seed`, `compare.py` seed check, probes pass `--seed pzr`, an `ero-e4` probe with `--seed other`) | implementer | W0, W1, W2, and render round 3 released | edits `crates/render-shared/src/{world,frame,sidecar}`, `crates/render-vanilla/examples/offscreen`, `tools/parity/render_scene`; byte-equal gate at each step; do not run at the same time as render round 3 |
| W6 world part DONE 2026-11-04 (the builder places basements and writes the stamps into new chunks; E51 dump: 9,976 building, 91,694 room, 4,065 cell lines and 2,217 chunks with 271,430 squares equal, 0 differences; tests `crates/world/tests/{basements,basements_dump}.rs`; the frame part waits for W3 to W5; CORRECTION: house_a's stairs row is in every seed, see `docs/design/world.md` deviation 11, so the "not for another seed" checks must use a scene at a location with several choices) W6 first proof: placement and stamps in the world builder (`place_world` or the save's `map_basements.bin`, `place_buildings`, `stamp_chunk` in chunk creation); harness checks `seed.stairs_row` in `extra_checks.py`; probe `render_scene_seed_b` | implementer, then harness author | W2 for the world part (can land before W3 to W5); W5 for the frame check | edits `crates/world`; the stairs row of house_a (y 9378, x 10694 to 10698) appears for `pzr`, not for a seed that places nothing there |
| Negative golden (needs a new scene: house_a has the same basement in all 55 saved worlds; pick a location whose stamp differs between two seeds, `docs/design/world.md` deviation 11): one oracle client run of `r_cut_a_1` on a seed with no basement at the house_a location (`screens.py --seed`, chosen with `tools/oracle/pzmap_basements.py`) | harness author | client lock | independent of the code steps; makes "not for other seeds" a check against the stock |
| DONE 2026-11-05 (implementer; `docs/design/world.md` deviation 14 and the W7 measurements: 91 to 31 bytes per object, lookup 30 to 10.5-16 ns per square, gate 176 of 176 equal, content hashes equal, model check in `terrain/model_tests.rs`; render's `cutaway_facts` reads the flag word, `player_sight` had nothing to derive; left for W10: sky-open update on edit, dirty bit, change log, promotion) W7 chunk arena in `pz-world` (`Chunk`, `LevelSlab`, `ObjectArena`, `SquareFlags`, room slots, building reverse index); render cut-away facts and sight read `SquareFlags` | implementer | W3 | edits `crates/world` and `crates/render-shared/src/world/cutaway_facts.rs` (render's own `sight` module is gone since W9); model check against a `Vec<Vec<Object>>` model; records chunk creation and lookup times in the roadmap log |
| W8 DONE 2026-11-05 (`pz_world::objects` and `pz_world::basements`; probes in `crates/world/examples/world_map_probe`; engine dumps of the three harnesses byte-equal, gate 176 of 176 equal; `docs/design/world.md` deviation 15) move the object rules and the basement rule modules (`maps/objects/`, `placement`, `world`, `merge`, `chunk`) from `pz-data` to `pz-world`; probes follow (roadmap 4.4) | implementer | W2; `crates/data` free of other agents | `map_files`, `map_basements`, `map_extras` harnesses unchanged in outcome; may run before W6 |
| W9 first half DONE 2026-11-05 (`WorldSource` deleted, no `pz_data_maps` and no `pz-erosion` in render-shared, could-see and can-see from `pz-vision`: cut flags 171 of 172, 183 of 184, 539 of 540 with 2, 4, 2 extra, as before; allowed row and architecture row edited). Left: the render-local cone of `world/vision.rs` still lights squares and lamps (see the vision requests below) W9 cleanup: delete `WorldSource`; render-shared drops `pz_data_maps` imports and the `pz-erosion` dependency | implementer | W3 to W7 | allowed row for `pz-render-shared` edited |
| W10 DONE 2026-11-05 (`pz_world::edit`: `WorldEditor`, `WorldCommands`, `ChangeLog`, `EditableWorld`; chunk dirty bit and revision, world revision, sky-open update on edit, promotion through the unchanged `pz-entities` API; `PhaseContext::{world_view, world_commands}`; model check in `edit/tests.rs`, 1, 4, 8 worker test `crates/sim/tests/world_edits.rs`; gate 342 shots 0 differ, content hashes equal; `docs/design/world.md` deviation 16 and the W10 measurements) world edits: `WorldEditor`, `WorldCommands`, `ChangeLog`, revisions, dirty bits, promotion; `PhaseContext` carries the view and the commands | implementer | W7; the entity-store promotion API | edits `crates/world`, then `crates/sim`; model check and a 1, 4, 8 worker determinism test. Left: `WorldView::object_state` still answers the kind's default (see the open items below); the cost of an edit is dominated by `TileCatalog::facts` (144 ns a call, recomputed from the definition; see below) |
| W11 DONE 2026-11-05 (`SaveOverlay` in `build/overlay.rs`, `WorldRecipe::save`; 1,344 of 1,344 golden chunk files (95,344 squares) load, content hashes equal the decoded files', 61 of 61 saved placement files equal the codec's, gate 342 shots 0 differ, content hashes of the samples equal; `docs/design/world.md` deviation 17 and the W11 measurements) saves read-only: chunk files and `map_basements.bin` through `pz-save` (`build/overlay.rs`). Left for the write step: the object records the world does not hold (deviation 17 e), `map_worldgen.bin` (no codec), window sprite changes for saved windows, a render or client option that opens a save | implementer | W7, W10 | the 1,344 golden chunk files load and read back equal; 61 saved placement files equal the codec's |
| Spec questions from the world design: stamp before or after the erosion visit of a chunk; special-object list order; whether window sprite changes (map-files O5) can be applied once at catalog build without changing any dump | spec writer | none | `docs/design/world.md` section 7, Q-order and questions 4, 11; answers go to `spec/data/map-extras.md` and `map-files.md` |
| Vision spec complete and shared vision crate: DONE 2026-11-05 (spec writer: `spec/render/vision.md` three passes; implementer: crate `pz-vision` in `crates/vision`, allowed row and architecture row added, crate count 31; harness `vision` PASS: old 36 scenes 98.20 / 97.82 percent could-see / can-see, doors 97.89, fences 99.26, levels 98.59, isolated obstacles 96.45, server 27 differing squares of 2,523; API in `docs/design/vision.md`; the render crates still keep their own could-see model until W9, which gains the `pz-render-shared` to `pz-vision` edge) | spec writer, then implementer | `spec/render/vision.md`, line-of-sight rules (C24a), the cone and circle measurements; a crate name and place in the graph (probably in the sim layer next to `pz-light`; decide with check-deps) | feeds fog of war, the cut-away flags (fixes the extra cut squares, C24a), zombie senses later |

| Finish the original-interpreter measurement: the other 10 of the 12 per-tick workloads (client Lua over a fake engine), `micro_bridge` against real objects on both sides, a quiet-machine rerun | harness author | the fake engine rewritten in Lua (about 150 lines; plan in the lua-pertick addendum), a quiet machine (load under 4) | first pass measured only `micro_pure` (original 163 us per tick, ours JIT on 28.3 mean, 5.8x) and `micro_bridge` (308 vs 102.8, 3.0x); memory of `micro_pure` 4.5x lower with the JIT on; no "5x" claim is supported yet; raw data under `.local/lua_speed/` |

Harness note for render round 3 (2026-11-05, harness author): the four RMSE limits that rose in round 2 (`r_indoor`, `r_int_house_b2`, `r_int_office`, `r_int_items_office`) are provisional raises at the exact measurement, with return condition **the render scene reads door states from the golden run**. The offscreen example has no door-state input yet: add one (for example `--door-states FILE`, or read the listing in the golden sidecar of the scene's run; `tests/oracle/render/check_door_open.py --states RUN` prints them; open door = the sprite two places after the placed one, alpha about 0.6, spec `objects.md` D4 to D10), make the probes of `tools/parity/render_scene/scenario.toml` pass it per scene, then lower the four limits back to the "before" column of the README section "Provisional limit changes" (door shares: +0.109, +0.633, +0.048 and +0.870 changed, +0.038 and +0.327 changed). The thin-line limit is now the stray-line score (`max_stray_score`, per million, README "Stray-line score"): a round that raises it by more than a few pixels has probably put a seam in; one that moves it by 1 to 2 pixels while a door or tree starts to agree has not.

Render spec results of 2026-11-05 (read by the coordinator from the spec writer's report): R-dooropen answered (the map holds every door closed; the stock opens interior doors of eligible houses at random at world start, about 0.66 per door, same states across all scenes of one run; open door = sprite two places later, alpha about 0.6): the world-generation pass belongs in `pz-world`, and the render scenes must take the door states from the golden run (`tests/oracle/render/check_door_open.py --states RUN`). R-latepass-members answered (shifted: Translucent geometry property tiles and windows; not: walls, door frames, floors, roofs, ground cover, closed doors); the `r_sprites` script-placed sprites still fit no shift (hypothesis: only objects present at chunk build are shifted). R-translucent-chunks needs one scene (two overlapping pieces across a chunk corner, NE and SW, plus its mirror); R-tieorder narrowed (tile step is 63.75 grey levels; 16-bit per-chunk depth buffers fit 40 of 56 labelled pixels; exact reproduction would need a 16-bit buffer, a structural change).

## Lua VM follow-ups after step 6.1d (probe battery 732 of 751 lenient, 665 strict; read by the coordinator 2026-11-04)

| Task | Role | Needs | Notes |
|---|---|---|---|
| Four-value `pcall` (spec E9) in the host layer, and the number metatable and Java-side stand-in members in the boot shim (`string.__index`, `string.sort`, `coroutine.__index`, `math.isBetweenInclusive`, `math.length2`, `math.length2sq`, `math.rangesOverlap`, `debug.setmetatable(0, {__index = {}})`) | implementer | `crates/lua`, `crates/lua-api/src/boot/shim_source.rs` | the 3 pcall probes and 5 shim probes; shim text lives in `shim_source.rs` (compiled in), not in `.lua` files |
| Wider probe sweep for `%.15g/%.16g/%.17g/%.17f` over about 40 values of sin, cos, tan, exp, log, atan | spec writer | stock server | the 6 math probes; finding of 6.1d: the game's exp(1) digits come from the double e, not fdlibm's value, so no StrictMath port yet |
| Call depth limit probe (bisect between 190 and 5,000 nested calls), `-0` as table key, `os.time{...}` zone | spec writer, then implementer | stock server | 1 probe each |
| Length cache for `t[#t+1]` and `table.insert` in compiled code | implementer | 6.1c | patch 0008 costs 1.6x at 1,000 elements and 8x at 100,000 in compiled code (9.7 to 15.8 ms; 8.4 to 68 ms): decide with the parity-cost rule (cheaper without changing behaviour) |
| Unicode string semantics | implementer (design in the spike notes: UTF-8 in memory, character-index conversion in the string library, an ASCII flag on the string object, guards in the `#` assembly and the string recorders, 500 to 700 lines) | decide when shipped content needs it | closes 4 probes; usage: 3 of 1,395 shipped Lua files contain non-ASCII (comments only), 326 of 8,663 mod Lua files do |
| Blockers (4 probes): `yield across pcall`, `coroutine.wrap` error propagation, yield across a metamethod | none | none | the game's own behaviour needs a rewrite of the pcall/yield frame subsystem or aborts the host run; accepted as the documented difference unless a mod needs it |

Open questions from the `pz-save` extension (agent report 2026-11-04, for a spec writer; `spec/QUESTIONS.md` was outside that agent's paths): (1) wool and eggs-today presence follows the spec's species lists (ewe, ram; hen, turkeyhen), not the animal definition files, and a nest-box animal has no length wrapper, so a modded species with extra fields would fail its chunk; (2) the spec counts 50 mannequins, the 10-world golden set has 51; (3) the human visual rejects a set flag bit 1 and the first flag byte (unlisted-bit rule, E6), no golden file sets it.

Update 2026-11-04 (step 6.1e implementer): done: the four-value `pcall` and `coroutine.resume` in the host layer (`crates/lua/src/failure_report/`), the boot shim members, the length shortcut (patches 0018 to 0020: append loops 18x to 2.4x stock; a JIT-dependent `#` fixed), the `assert` and chunk-name amendments. Open, in order of use:

| Task | Role | Needs | Notes |
|---|---|---|---|
| Unicode string semantics (patch 0021 and up, plus the Rust boundary) | implementer | `spec/lua-vm/unicode-strings.md` (arrived) and its three tables | plan and cost estimate in the spike notes, "What the Unicode spec asks for": byte form with one encoding per unit, an all-ASCII flag in the string object, unit-aware string library and pattern matcher, lexer rules U20 to U22, conversions at the bridge and the file reader; about 700 lines, sanitizer and fuzzer rerun (the fuzzer needs generators for multi-byte text) |
| VM runtime error texts and Java class suffixes (`spec/lua-vm/error-texts.md`, 208 cases in `expected/error-texts.tsv`) | implementer | the spec (arrived) | 33 of the 51 `pcall` cases and the 67 lenient-only battery probes; no `file:line:` prefix is ever added in the game, stock LuaJIT adds one; rewrite of message formatting in `lj_err.c`, `lj_meta.c`, `lj_debug.c` and the library argument checks |
| Table keys: `-0` and `0` are two keys (K3), NaN is an ordinary key (K4; reverses the NaN half of patch 0015) (`spec/lua-vm/table-keys.md`) | implementer | the spec (arrived) | about 100 lines in assembler, C and recorder; update the tests that expect the old NaN rule; sanitizer and fuzzer rerun |
| `os.time`, `os.date`, `os.difftime` (`spec/lua-vm/os-time-date.md`, `expected/os-time-date.tsv`) | implementer | the spec (arrived) | UTC calendar with Julian rules, lenient fields; cheapest in the boot shim (Lua, about 150 lines) or the host layer |
| Math last digits (`spec/lua-vm/math-functions.md`, `expected/math-results.tsv`) | owner decision, then implementer | the spec (arrived) | the game returns the JRE's intrinsic `Math` results, which neither fdlibm nor libm reproduce on every sample; port the intrinsics, or accept last-digit differences |
| Call depth limit, coroutine yield rules | spec writer, then implementer | `spec/lua-vm/` (not there yet) | unchanged from the table above |
| Inline append in compiled code | implementer, optional | none | 2.4x stock on pure append loops, the 12 per-tick workloads do not move; design notes in the spike notes ("Looked at and not done") |

## Render API requests from the window client (implementer, 2026-11-04; for the render owner, not done by the client)

Status 2026-11-05: items 1 (`TileRenderer::render_into`, `RenderTarget::Texture`), 2 (`GpuContext::from_parts`) and 3 (`ViewDescription`) are done, see "Client must not name a renderer"; item 4 is done for the cut-away facts only (pan frame about 77 ms to about 23 ms, measured in the render implementer's roadmap entry of 2026-11-05); item 5 is open.

`pz-client` presents the renderer's picture today by `TileRenderer::render` (draw, read back to the CPU, upload again, blit). It works and the harness
`client_window` proves the window shows the same bytes as the offscreen path, but it costs a GPU-to-CPU-to-GPU round trip per new picture. Small
additions that would remove it and prepare per-player views (docs/plans/extensions.md, "Local splitscreen idea"):

1. **Draw into a caller's texture.** `TileRenderer::render_into(&self, frame: &Frame, target: &wgpu::TextureView, target_format)` (or a `render_to_texture`
   that returns the screen texture without reading it back): the final pass already writes a screen texture; the client would blit or draw it straight to
   the swapchain image (the swapchain is `Bgra8Unorm` or `Rgba8Unorm`, non-sRGB; the final pass is built for `Rgba8Unorm`, so either make its output
   format a constructor parameter or keep one extra copy). `render` stays for the offscreen example.
2. **A constructor for `GpuContext` from parts** (`GpuContext::from_parts(device, queue, adapter_info, software)`): the window client must open the device on an
   adapter that can present to its surface, so it builds the struct by literal today; a constructor lets the struct grow fields without breaking it.
3. **A view description for `build_frame`.** It takes a `Shot` (a scene-file object with a name, phases and objects) plus a `Camera`; a client has none of that.
   A `ViewDescription { player: LocalPlayerId-like index, position, level, zoom, target size }` plus a separate "what is in the world" input would let the
   client, the offscreen example and a splitscreen compositor share one entry. The client now edits `shot.settings.{x,y,ox,oy}` to move the cut-away viewpoint.
4. **Cache between frames.** Every camera step rebuilds the whole frame (about 0.13 to 0.23 s measured, release build); panning redraws at 5 to 8 pictures per
   second. Chunk-picture caching (architecture "Presentation first") is the fix; until then the window presents the last picture at the display rate and only
   redraws when the view changed.
5. **Zoom by draw size, not window size.** Zoom factors above 1 build a larger world picture and scale it down (final-pass S2); at 2.5 the picture is 3200 by 1800
   for a 1280 by 720 window. Fine for now; revisit with the cache.

Window-side items that need other owners: points-to-pixels scale for the mouse on high-density displays (platform, later); real audio output (platform, with the
audio spec); a software-Vulkan driver on this machine so the hidden-display harness can run without a GPU (the harness has `--software`, untested).

## Client must not name a renderer (owner, 2026-11-04)

**DONE 2026-11-05 (render implementer).** `pz-render-shared::view`: trait `RenderView` (`name`, `frame_maker`, `draw_frame`, provided `draw(&ViewDescription, &dyn WorldView, RenderTarget)`), `ViewDescription` (player, camera, facing, zoom, target size, lighting; `areas_needed()` for the caller to load), `RenderTarget` (`Texture(&wgpu::Texture)`, `Picture(&mut Picture)`), `FrameMaker` (the CPU half every view shares), `ViewStart`; `pz-render-shared::gpu::GpuContext` with `from_parts`; `pz_render_vanilla::create_view` is the factory (`TileRenderer::render_into` draws into the caller's texture, no readback); `pz_render_enhanced::create_view` answers "not built yet". `pz-client` names a renderer only in `crates/client/src/views.rs` (`choose_view`, `RendererKind`, `--renderer vanilla|enhanced`); it reads the world through `WorldView` (`world.rs`, built by `open_world`). The offscreen example creates its view with `create_view` and draws shots through `FrameMaker::make_for_shot` and `draw_frame` into a `Picture` target (its seam checks keep a `TileRenderer` of their own: they need the world pass alone). Open from this section: a per-chunk cache of anything but the cut-away facts (`SquareFactsCache`: gather and the frame are rebuilt per picture); a viewport for split screen (one description per player, a compositor); `ChunkRef::revision()` is constant until W10 so the cache never invalidates; the cache is not evicted when chunks are released. Gate: `client_window` 5 of 5, pictures equal to the offscreen path pixel for pixel.

Problem (checked by the coordinator in `crates/client/src`): the window client is wired to the vanilla renderer. It imports `pz_render_vanilla::GpuContext` in `display.rs` and `gpu.rs`, constructs `pz_render_vanilla::TileRenderer` in `app.rs`, and builds frames with the offscreen harness vocabulary of `render-shared` (`SceneFile`, `Shot`, `WorldSource`, `ErosionSetup`, `build_frame`) in `scene_view.rs`. `docs/design/architecture.md` says `pz-render-shared` holds the pass and buffer interfaces that views plug into and that `pz-client` picks vanilla or enhanced (enhanced behind a cargo feature), so the client should not know which view draws.

Target design, to be done by the render owner after round 3 and before or with W3 to W5 (same files):
- `pz-render-shared` defines the view interface: a `RenderView`-style trait (create from a device, `draw(view description, world view, target)`), the view description (camera, zoom, player index, target size; the splitscreen rule), the target (a caller-owned texture or an offscreen picture), and the GPU context type (`GpuContext` moves into shared with a `from_parts` constructor so the client builds it from its own device).
- `pz-render-vanilla` implements that trait and exposes one factory function; `pz-render-enhanced` the same behind the feature.
- `pz-client` names a renderer in exactly one place (a `choose_view(kind)` function with the cargo feature and a `--renderer` option); everything else in the client holds `Box<dyn RenderView>` and the shared types.
- The client reads the world through `WorldView` (W3), not `WorldSource`; scene files and `Shot` stay in the offscreen harness path only.
- Includes the agent's four requests: render into a caller's texture with no readback, a view description instead of `Shot`, `GpuContext::from_parts`, a per-chunk cache.
- Gate: `client_window` still passes 5 of 5 with 0 differing pixels; `cargo xtask check-deps` unchanged or with the rule edits listed.

## Audio (written 2026-11-04, from [audio](../design/audio.md); owner direction: SDL3 unless replicating FMOD is impossible or very hard)

Decision: FMOD from the user's install, loaded at run time (2.03.09 measured), SDL3 stays window, input and the fallback output. Every brief: read
`docs/design/audio.md`, `docs/legal-notes.md` "FMOD (2026-11-04)", `spec/audio/*`; every run silent (`PZR_AUDIO=nosound`, no-sound output types only);
never touch other apps' audio streams; no FMOD file, header, bank or probe output committed. Start A1, A2 and A4 together (three agents), then A3.

| Task | Role | Depends on | Notes |
|---|---|---|---|
| A1 Ask FMOD and The Indie Stone (question lists in the legal notes); owner decides on registering a free FMOD licence for the project | owner / assistant | none | no code; replies go into `docs/legal-notes.md`; save the current FMOD EULA and attribution page text to the private notes (our fetch could not read them) |
| **DONE 2026-11-05** A2 `pz-audio` skeleton: `SoundBackend` trait, ids, `Silent` and `Recording` backends, `SoundTable`, `Emitter`; move `AudioOutput`/`SilentAudio` out of `pz-platform`; dependency rows (`pz-audio` core only; `pz-lua-api`, `pz-client` gain it) | implementer | none | edits `crates/audio` (new), `crates/platform/src/audio.rs`, `xtask/src/allowed.rs`, root `Cargo.toml`, architecture crate table, conventions (unsafe list), `AGENTS.md` count; gates incl. `cargo xtask check-deps` |
| **DONE 2026-11-05 (no-sound mode; live mode built, never exercised)** A3 FMOD loader and `Fmod` backend (no-sound first) with the 159 functions of `spec/audio/fmod-api-subset.tsv`; version gate; fake function table for unit tests; harness `audio_banks` (5 banks, 4,620 events, 214 buses, 17 VCAs, 43 globals, 3,403 of 3,439 script events resolve) | implementer | A2 | `crates/audio/src/fmod/**`, `tools/parity/audio_banks`; adds `libloading` (record reason and licence); skip cleanly when the install is absent |
| A4 Call-trace interposer (`LD_PRELOAD` C library of our own, forces no-sound output, logs the FMOD calls) and trace format `pzr-audio-trace/1`; try the menu click first; launcher sets `PZR_AUDIO` | harness author | none | `tools/audio/trace_shim/`, `tools/oracle/**`, `docs/dev/tool-formats.md`; answer question `audio.trace.interpose.001`; client lock; silent rules of `docs/parity/oracle.md` |
| A5 Trace scenarios and a spec per category, in this order: ui, footsteps, zombies, weapons, ambience and weather, music, vehicles, radio (plus options and volumes, occlusion, instance caps, remote events) | spec writer | A4 | `spec/audio/**`, ledger `spec/ledger/audio.tsv`, provenance; reads class E only where a trace cannot answer |
| **DONE 2026-11-05** A6 Lua sound surface in `pz-lua-api`: `getSoundManager()`, emitters, `getFMODSoundBank()` and the `OnLoadSoundBanks` loader (14 voices, 2 footstep sets), ids; harness against the api_dump names | implementer | A2; A5 for return values | `crates/lua-api` sound module |
| **DONE 2026-11-05** A7 Client wiring: backend from settings (`audio.mode`), audio thread, per-frame update, listeners per local player, pause and resume; `audio.*` settings | implementer | A2, A3 | `crates/client`, `crates/settings` |
| A8 Options and volumes to VCAs and buses; pause-menu snapshots | spec writer, then implementer | A4, A7 | `spec/audio/options.md` |
| A9 Category drivers (ui, footsteps, zombies, weapons, ambience and weather, music, vehicles, radio), one spec and one harness slice `audio_trace` each | implementer | A3, A5, A6, A7 | presentation layer in `crates/client/src/audio/`; world noise for zombies stays in the sim and is not audio |
| A10 Fallback: mixer in `pz-audio`, SDL3 audio device in `pz-platform`, loose-file decoders (measure `lewton`/`symphonia`, `hound`), the 16-name map | implementer | A2 | `audio.mode = fallback`; expected gap: 99.5 percent of sound names silent; state it in the README |
| **DONE 2026-11-05** A11 Credit line "FMOD Studio by Firelight Technologies Pty Ltd" in credits/about, `THIRD_PARTY_NOTICES.md` entry (FMOD used from the install, not distributed) | implementer | A1 reply | `crates/client`, notices file |
| **DONE 2026-11-05** A12 Silence check: a launcher or test fails a client start without `PZR_AUDIO`; pactl stream watch stays | harness author | A4 | `tools/oracle`, `tools/protocol`, `xtask` |
| A13 Version-port: rerun `tools/audio/fmod_probe.py` on a new build and diff version and counts | harness author | none | `docs/versioning.md`, version-port skill |

**Waiting for A5 (stand-ins of the Lua sound surface, A6, 2026-11-05).** These behave sensibly and are documented in the module docs of
`crates/lua-api/src/sim_api/sound/`; each needs a trace spec (return values are `audio.lua.returns.001`, unspecified) before it can be called exact:
- Failure value of a play call: `0` (unknown name, muted UI, a sound table without clips). `stopSound`, `stopSoundDelayRelease` return `1` when the sound was
  the emitter's and is stopped, else `0`; `stopSoundByName` returns the count. The original's values are unmeasured.
- `playSound(name, boolean)`, `playSoundLooped`, `playAmbientSound`: the boolean and the "looped" names change nothing (the script's loop flag decides).
- `setTimelinePosition(long, String)` reads the text as milliseconds and ignores anything else; `stopOrTriggerSound*` fades out and never looks for a sustain
  point; `hasSustainPoints`, `hasSoundsToStart` answer false; `set3D`, `randomStart`, `setPlayRemoteEvents`, `clearParameters`, `tick` are accepted.
- Sounds at a square (`PlayWorldSound*`): played at the square's corner coordinates; the floats after the square and the loop flag are not applied.
  `PlaySound*` and `playAmbient`, `playNightAmbient` play on the screen. The `Wav` variants stream the named file in the Primary group.
- Music (`playMusic`, `setMusicState`, ...): the name and state are kept and read back; nothing is played (the music is one adaptive event, category 7).
  `getMusicPosition` is 0, `getCurrentMusicLibrary` is empty.
- Volumes (`setSoundVolume` ... `setVehicleEngineVolume`): clamped to 0..1 and read back; they do not move a VCA (task A8). `GameSounds.loadINI`/`saveINI`
  do nothing.
- Pause and resume (the manager and the globals) pause and resume the whole backend; `pauseSoundAndMusic(true)` is the same as without the argument.
- `playServerSound`, `sendPlaySound`, `stopSound`, `isSoundPlaying`, `reloadSoundFiles`, `testSound` (globals): argument shapes unmeasured, accepted and
  ignored (`isSoundPlaying` answers false). `getFMODEventPathList` returns a plain Lua array of the loaded `event:/` paths, sorted.
- `AmbientStreamManager` calls are accepted and start nothing (category 5). `getVoice` and `getFootstep` return plain tables of the entry's fields.
- The emitter methods of `CharacterSoundEmitter` use the shapes of `FMODSoundEmitter` (the oracle's signature run did not cover that class).
- Not built, no spec: `FMODDebugEventPlayer` (18 signatures), `GameSoundClip`, the music configuration tables, `setParameterValue` and `addParameter` with a
  parameter description object. World noise and radio are other areas.


## `pz-sim` first rules (implementer, 2026-11-04; what is left after the first simulation slice)

`pz-sim` now runs the clock, the multiplier, typed options and tunables, a `Character` made of `pz-actors` components with an inventory of `pz-items`,
the Characters phase, and the engine-path case runners (`sim_body_engine`, `sim_items_engine`). Left for later agents:

| Task | Role | Needs | Notes |
|---|---|---|---|
| Fill `OptionSource` from the real option readers | implementer | `pz-lua-api` or `pz-server` (they may depend on `pz-data-options` and `pz-sim`) | `pz_sim::OptionSource` is implemented by the test case runner over a case's `setup`; the game's version reads `pz_data_options::{SandboxOptions, ServerOptions}` (`day_length_minutes()` is the sandbox derived value D1) and later the Lua option objects. `pz-sim` may not depend on `pz-data-options` or `pz-data` (not in its row of `xtask/src/allowed.rs`; the item data comes in as `pz_items::environment::ItemEnvironment`, so it never needs to) |
| Fill `SimTunables::from_table` from `ZomboidGlobals` | implementer | `pz-lua-api` | the Lua boundary calls it once after mod Lua and the boot event (spec tunable-constants T1, T4); a missing key stops start-up |
| Retire the per-crate case runners | implementer | the engine path green for a while | `crates/actors/tests/sim_cases` and `crates/items/tests/sim_cases` run the same files on the bare rules; `harness sim_body` and `sim_items` stay until the owner says; then delete both, their harness folders and `ScenarioPlayer` (about 1,800 lines of duplicated dispatch) |
| Drop an inventory when its character is removed | implementer | `pz-items` | `ItemStore` has no way to remove a container or an item, so `World::despawn_character` leaves the inventory and its items in the store; needs `ItemStore::drop_container` once saves or long runs matter |
| Sleeping multiplier (frame-time-multiplier M6) and the client clamp (M4) | implementer | spec writer for the source-only parts | `UpdatePacing` has neither; no tick comes near the clamp, and sleeping is not specified yet |
| Boredom is tick-rate dependent | spec writer / harness author | step 5.5 harness `sim_determinism` | boredom in a room grows with the idleness of the previous update (spec B5, quirk Q089), so 10 and 60 updates per second differ by about 9 percent after one second (hunger and thirst match to 1e-3); the original has the same dependence on its frame rate. The determinism harness must not require boredom to be rate independent, or the owner decides to fix Q089 behind a switch |
| Calendar on the clock | spec writer | `sim.clock.calendar.001`, `sim.clock.nights.001` in `spec/QUESTIONS.md` | month, year and day of the month; the night counter's turnover hour |

### Requests from the vision crate (implementer, 2026-11-05)

Open items for other owners; nothing in `crates/world` or `crates/render-*` was edited for them.

| Request | Role | Notes |
|---|---|---|
| DONE 2026-11-05 except the last clause (the cone code and the scene's stats as `ViewerState`: the picture's lamps and square light still use the render-local cone of `world/vision.rs`, 147.6 degrees and a circle of 3.385, the vision crate's settled cone is 144 and its circle 3.5; switching them moves lit squares, so it waits for a render round with the stats) W9 render switches to `pz-vision`: `pz-render-shared` gains the edge to `pz-vision` (row in `xtask/src/allowed.rs`, architecture row), its sight model (`world/sight.rs`) and cone code are deleted, the cut-away flags read `SightField::could_see` of `ClientVision::update`, the offscreen example passes the scene's stats and the listed light as `ViewerState` | implementer | measured first: `check_cutaway.py` with the crate's could-see flags gives 171 of 172, 183 of 184, 539 of 540 flagged squares (2, 4, 2 extra), equal to the reference model; run the render gate before and after |
| (W10 built the entity side: `edit::object_state_of(&Entities, ObjectRef)` reads a promoted object's state and `WorldEditor::set_object_state` writes it; what is left is the trait: `WorldView::object_state` takes no entity store, so it needs the `WorldReader { map, entities }` bundle of `world.md` section 2.2 passed as the `&dyn WorldView`, and `SightBlock::read` needs the position of an object, not only its `ObjectRef`; not small, so not done in W10) `WorldView` needs the state of doors and curtains held by entities (`object_state` returns the kind's default today; the crate reads the open flag of a door sprite and the closed property of a curtain sprite as well, V10) and the objects that are not map objects: barricades and player-built doors and windows. `pz-vision` has the edge-object kinds ready (`EdgeObjectKind::Barricade`, `ThumpableDoor`, `ThumpableWindow`, rules V2 unit tested) and makes none from a world yet | implementer (world, step W10) | needed when objects get entities; `ObjectKind` has no thumpable or barricade kind |
| DONE 2026-11-05 in W11 (cache by sprite id, `table_mut` guard refreshes the sprites `make_window` logs; edit 377 to 488 ns down to 28 ns, content hashes equal; `world.md` deviation 17 g) `TileCatalog::facts(id)` recomputes the facts from the sprite definition on every call (144 ns measured in the W10 probe on this machine, load average 17 to 19); every edit calls it once for each object of the square to work the flags out again, so placing or removing an object costs 390 to 400 ns where the entity-store spike measured 10 to 65 ns for the list edit alone. A cache by sprite id must be invalidated when the map rules change definitions while chunks are made (map-files O5, `TileCatalog::table_mut`), so it is not a one-line change | implementer (world) | measure edits again after; the model check in `edit/tests.rs` and the content hash of `world_probe` are the guards |
| `SpriteFacts`: door axis (`doorN`, `doorW`) and curtain side (`attachedN`, `attachedS`, `attachedW`, `attachedE`) are read by `pz-vision` from tile flag names through `TileCatalog::sprite`; a door side and curtain side fact in `SpriteFacts` would replace those reads | implementer (world) | low priority; behaviour is the same |
| DONE 2026-11-05 (implementer: `SquareFlags::of_objects` joins the objects' tile facts and decides each edge from the union, `SpriteFacts` gained the per-edge cut-piece facts, cut-away wall-like test per square (C26); all 58 cases of `walls_cases.tsv` pass in every object order; vision levels family 98.59 to 98.99 could-see, gate tightened to 98.9; `docs/design/world.md` deviation 18). ANSWERED 2026-11-05 (spec `render/vision.md` V31, V32, V33; cases `tests/oracle/vision/walls_cases.tsv`): the edge bits are decided per square from the union of the objects' flags, minus the transparent flag when an object has the edge's cut flag without its transparent flag (and not the corner post). Implementer (world): change `SquareFlags::of_objects` and its unit tests; vision harness levels gate can then tighten. Wall bits per object or per square (spec question `render.vision.los.walls.001`) | spec writer | measured effect in the question. W7 (2026-11-05) kept the world's rule and wrote it down in `crates/world/src/terrain/flags.rs`: edge-block bits per object, cut-away wall-like terms per square |
| Near circle and tiredness (spec question `render.vision.circle.001`), stat to moodle level for drunk and panic (the crate takes moodle levels; the probe maps the scenes' stats by hand) | spec writer, actors implementer | the crate follows V18 as written |
| Cross-level sight: floors, transparent floors, roofs, basements (V25 not measured); the crate computes the viewer's own level and has the level step rule (`level_step_blocked`, V1) unconnected | spec writer (scenes), then implementer | `ClientVision::update` returns one level |
| Zombie senses: `line_clear` is ready for `pz-zombies` (`LineResult`, `LineOptions { ignore_doors }`); build one `SightBlock` per area and use `line_between` for many lines | implementer (zombies) | the crate has no hearing code |

## Lua VM after the exact-rules measurement (coordinator, 2026-11-05)

Measured rules are in `spec/lua-vm/` (Unicode U1 to U40, math M1 to M8, number-format F1 to F10, call depth, table keys K1 to K9, os T1 to T13, coroutines Y1 to Y14, error texts 208 cases, limits). Step 6.1f (error texts, `-0` and NaN keys, os in the shim, call depth, coroutines) is running. Next:

| Task | Role | Notes |
|---|---|---|
| 6.1g Unicode strings (UTF-16 unit semantics, U1 to U40: `#`, sub, byte, char, upper and lower as full JRE case mappings, pattern classes, lexer rules incl. raw non-ASCII becoming U+FFFD, BOM load failure, file reader and writer) | implementer | after 6.1f releases the patch work tree; own patches; 326 of 8,663 mod Lua files use non-ASCII text |
| Math functions (DONE 2026-11-05, patch 0045: fdlibm 5.3 from netlib, rows equal to the game: 1,129 of the 1,147 rows of the fifteen functions, 18 last-digit differences listed in `crates/lua/tests/math_results.rs`; see roadmap 2026-11-05 and QUESTIONS `lua.vm.math.rounding.001`): use a permissively licensed fdlibm-derived C implementation inside the VM for sin, cos, tan, exp, log, log10, sqrt, tanh, sinh, cosh, asin, acos, atan, atan2, pow, ceil/floor etc. | implementer | measured: the game equals the JRE's `Math` on every sample, fdlibm differs on 1 to 7 percent of inputs, libm on up to 29 percent; so fdlibm is the closest legal route; check the fdlibm licence text and put it in THIRD_PARTY_NOTICES.md; keep the spec's expected rows as the test and report exact agreement; this is still a documented last-digit difference, not parity |
| Number format digits (DONE 2026-11-05, patch 0046, origin ported: 3,772 of 3,772 recorded strings, 552 of 552 grid strings, 6,532 of 6,532 of the math probe; the hang is a documented limit, not reproduced) (`%.15g`, `%.16g`, `%.17g`, `%.17f`, `%e`: the game's own arithmetic-noise algorithm) | implementer | model in `tests/oracle/lua_vm/numfmt_model.py` reproduces 6,531 + 368 strings; ledger row is `origin: ported` (class E read for the routine): keep it in its own module and note it for the release audit; do not reproduce the hang below |


## Movement and combat in `pz-sim` (implementer, 2026-11-05; what is left)

Built: the speed variables (`pz-actors/src/movement/`, the Movement phase), the injuries of the body parts, the shoe and bag factor, the
combat configuration held and read live by the `World`, the melee critical chance, the jam check, the melee damage chain as specified,
`pz-sim/src/collision.rs` (`can_step`, `can_hop`, `square_is_free`). Harnesses `sim_move_engine` (374 cases) and `sim_combat_engine` (179).
No allowed-edge change was needed (`pz-sim` already lists `pz-world`; the dev-dependency uses its `testing` feature for `FlatWorld`).

| Task | Role | Needs | Notes |
|---|---|---|---|
| Per-edge listing of the edge scan | harness author | stock server, bot | probe m5 recorded counts by feature combination only (each edge twice, only the loaded squares); a listing of a 20 by 20 area with coordinates lets `crates/sim/tests/collision_real_world.rs` compare edge by edge (QUESTIONS `sim.movement.collision.002`); also explains the 365 "not free" squares |
| Movement of a character along squares | implementer | client rates (`sim.movement.tiles.001`), `pz-world` loaded in the sim | the speed variables exist; nothing moves a character yet; `can_step` and `square_is_free` are the first tests of a step |
| Endurance cost while moving, endurance recovery | implementer | `sim.movement.endurance.001` (a moving subject) | spec E1 to E4 are source only |
| Hand-held bags in the shoe-and-bag factor | implementer | spec writer (V4 source only) | built for worn bags only |
| Melee damage: close the 6 to 28 percent gap, panic and stress terms | spec writer, then implementer | `sim.combat.melee.002`, `.004` | `combat/melee_damage.rs` is the specified chain without a fudge factor; no harness for it yet (statistical, 22 batches in the spec) |
| Hit chance of a ranged attack (F2), ranged critical chance beyond point blank | spec writer, then implementer | `sim.combat.crit.002` | only the point-blank critical term is built |
| Wire `World::update_movement`, `calculate_base_speed`, `critical_chance`, `check_jam`, `combat_config_mut`, `wear_item`, `injuries_mut` to the Lua API | implementer | `pz-lua-api` | plain public functions, no `pz-lua` dependency; names are the Lua methods (`IsoPlayer:calculateBaseSpeed` and the rest) |
| Fill `MovementQuirks` from the settings file | implementer | `pz-settings` wiring | three switches, all default to the original (registry rows to add: barefoot wounded walks faster, injury sign by side totals, negative speed variables) |

### Requests from the render seam (render implementer, 2026-11-05)

| Request | Role | Notes |
|---|---|---|
| The doors a golden run had open are given to `pz-vision` by patching its `SightBlock` after `SightBlock::read` (`block.square(pos)` clone, set `EdgeObjectKind::Door { open: true, .. }`, `block.insert`), because `WorldView::object_state(ObjectRef)` has no position and the world holds every door closed. When doors have entities (W10) the block reads the real state and `world/player_sight.rs` loses `open_the_doors_the_picture_shows` | implementer (world, vision) | a `SightBlock::read_with(world, area, levels, &dyn Fn(SquarePos) -> DoorOverride)` would also serve a hand-made scene |
| `pz_core::LocalPlayerId` is not re-exported by `pz-vision` or `pz-world`; render builds `ViewerState::on_foot(Default::default(), square)` (the only local player) because `pz-render-shared` has no `pz-core` row. A re-export, or the row, would let it name the type | implementer (vision) or owner (row) | no behaviour depends on it |
| `pz-render-shared` keeps its own copy of `sha256_hex` and an own `block_on` moved from vanilla; `pz-client` dropped its copy of `block_on` and uses `pz_render_shared::gpu::block_on` | implementer | `docs/dev/conventions.md` "No duplicated helpers": the `sha256_hex` copy is still open |
| One cut-away flag of 540 outside is still missing against the stock, and the check counts 2, 4 and 2 flags the stock does not have (vision.md V14); the 25 flags of the stairs row came back with the world builder | spec writer | measured, not investigated |

## Sim API through Lua (implementer, 2026-11-05; what is left after step 6.2's second slice)

Built: `crates/lua-api/src/sim_api/` and the harnesses `sim_body_lua`, `sim_items_lua`, `sim_move_lua`, `sim_combat_lua` (2,373 cases, 0 differing). No allowed-edge change was needed (`pz-lua-api` already lists sim, actors, items, entities). `cargo xtask check-deps` currently fails for another reason: the untracked `crates/audio` (`pz-audio`) is not in `xtask/src/allowed.rs`.

| Task | Role | Needs | Notes |
|---|---|---|---|
| Port the statistical jam comparator to the Lua path (`combat/jam`, 49 cases) and add the group to `sim_combat_lua` | implementer | `crates/sim/tests/scenario/jam.rs` | `checkJam` and `setJammed` exist in the API; the engine draws from the world's stream |
| Move `golden.rs`/`report.rs` copies (`pz-sim`, `pz-actors`, `pz-items` tests) to `pz_probe_kit::sim_cases` | implementer | none | the kit module is built and used by the Lua tests; three older copies remain |
| Accept functions through Lua (`ItemAcceptor` that calls the shipped `AcceptItemFunction.*`) | implementer | decision in `spec/QUESTIONS.md` lua.world-access.accept.001 | needs the world lent out during a call, or a list of the API reads the shipped functions make |
| Global state of a game: `getPlayer`, `getOnlinePlayers`, `isServer`, `isClient`, `getTimestampMs`, events (`Events.*.Add` firing) | implementer | event registry (HB-02) | the placeholders stay until then |
| The other methods of `IsoGameCharacter`, `InventoryItem`, `ItemContainer`, `Stats`, `Moodles` (hundreds) | spec writer, then implementer | specs per method | each needs a spec; only the runner's calls are real now |
| Zombies as entities (`IsoZombie` is a position-only stand-in) | implementer | `pz-zombies` entity bundle | `calculateCritChance` reads the position only |
| Signature check of the hand-written classes against the list | harness author | `.local/lua-api/surface.txt` | a test that lists every hand-written overload whose parameter types differ from the list's (the `getGridSquare` double-before-int case was found by a case, not by a check) |


Dedup note from the audio A6/A7 agent (2026-11-05): `pz-platform` has its own `LocalPlayerId` (`crates/platform/src/player.rs`) beside `pz_core::LocalPlayerId`; the client uses the core one via `pz-audio`. Merge them (one type in `pz-core`, platform re-exports or uses it) when `crates/platform` is next edited; rule "No duplicated helpers" in docs/dev/conventions.md.

## Player default looks softer than the old frames: what to set (investigator, 2026-11-05; evidence in `.local/renders/old_vs_now/`, numbers in the roadmap entry of the same date)

Owner: the old frame `.local/engine/erosion_a/r_ero_c.png` (and the old phone panels of `phone_house_a.png`) look much better than today's frames: crisp but still aliased, no bleed into the crate, window and electrical box and telephone clearer. Everything below was measured on `r_ero_c` and `r_int_house_a` with the offscreen example built at 02:03 on 2026-11-05 (settings wiring, late pass split into `quirk-late-pass-bilinear` and `quirk-late-pass-shift`). Faithful stays as it is.

**What made today's frames softer (one cause for window, electrical box, crate edges, telephone).** The late pass (windows, wall dressing such as the electrical box, translucent objects such as the crate and the telephone) is now drawn 0.44 pixel lower with a bilinear read, as the stock does. The old frame has none of it. Either late-pass switch off alone gives the old pixels (bilinear alone and shift alone each change nothing visible; both are needed for the softness). With `--profile faithful --setting quirk-late-pass-bilinear=false` the window crop (880,60,1010,200), the grass crop, the electrical box (960,160,1000,215) and the small window (1030,120,1075,195) are pixel-identical to the old frame (mean absolute difference 0.000, 0.000, 0.000, 0.000); today's faithful gives 0.62, 0.00, 2.55, 3.44. Telephone crop of `r_int_house_a` (535,101,626,190), Laplacian variance: before 1148, after 1103, today faithful 698 (stock 687), same switch off 1030.

**Proposals for the player default (`faithful-cosmetic`), each measured against the old frame (mean abs difference, whole frame without the two cut-away regions) and the stock (RMSE percent of the whole `r_ero_c` frame):**

| Setting | Distance to old frame | RMSE vs stock | Note |
|---|---|---|---|
| today faithful (late pass soft, blend on) | 0.90 | 3.88 | the stock picture |
| P1 late pass nearest and whole pixels (`quirk-late-pass-bilinear=false`, `quirk-late-pass-shift=false`), blend on | 0.084 (grass, window, electrical box 0.000; crate 1.12) | 4.09 | **the old look**; cost +0.21 RMSE |
| P1 + P2 below (crate cosmetic) | 0.066 (crate 0.01) | 4.10 | +0.01 more |
| P1 with blend 1/8 (emulated by filtering the blend-off frame, residual 0.3) | 1.01 | 4.18 | needs a weight setting that does not exist |
| P1 with blend 1/12 (emulated) | 1.86 | 4.34 | same |
| `faithful-cosmetic` as built now: blend off, late pass nearest | 3.70 (grass 4.07, window 3.20, electrical box 4.71) | 4.83 | Laplacian variance 2.2 times the old frame's (grass 3894 against 1756); more and harder dark pixels (below 40 of 255: 5.4 percent against 3.2) |

1. **P1, late pass nearest in the player default** (leaf `faithful.render.sampling.late-bilinear` and `late-shift` off in `faithful-cosmetic`, as `switches.rs` test line 190 already asserts). This is the cause of the owner's complaint; check that the settings owner's default really has both off and that the settings wiring has not put them back on (the file `.local/engine/render_scene/*` of 00:42 had them off, the binary of 02:03 has them on in `faithful`).
2. **Final-pass blend: decide with the owner, default on.** The old frame has the 1/6 blend ON (F2 was in from 2026-11-03). His words "barely any aliasing blur but still aliased" describe that frame. The plan in the settings wiring (blend off in `faithful-cosmetic`) gives a harder, speckled picture that is further from the old frame than today's faithful is (grass 4.07 against 0.00). Proposal: leave `fix-final-pass-filter` OFF in `faithful-cosmetic` (blend stays), keep it as a separate leaf the owner can flip, and show him `.local/renders/old_vs_now/blend_strength_grass_8x.png` (1/6 old, 1/8, 1/12, off) before deciding. If he wants the crispest, off costs 0.74 RMSE against the stock. A weight leaf (0 to 1/6) would need a render change; not built.
3. **P2, ground cover must not cut the crate (new cosmetic leaf, name for the settings owner: `faithful.render.cosmetic.ground-cover-behind-objects`).** In the stock and in today's frame two squares south of the crate square (10650, 9396, `construction_01_5`), (10650, 9397) `e_newgrass_1_28` and (10651, 9396) `e_newgrass_1_40`, draw blades over the crate, including faint edge pixels (alpha 16) that sit nearer in depth than the late-pass crate and cut holes in it (probe pixel (844, 268): blade key 17, depth level 1149, crate key 16, depth level 1097). Cosmetic rule: pixels of ground-cover sprites (`e_newgrass_*`, `d_plants_*`, `vegetation_groundcover_*`) of another square never win the depth test against a late-pass object of the square in front of which they were drawn (or: the late-pass depth test ignores them). Measured on the frame: inside the crate silhouette 269 pixels differ between old and today by more than 16, the stock agrees with today on 262 of them and with the old on 10, so this is a look-only change that departs from the stock in that spot (compatibility rule: no content touched). Cost with the crate boxes taken from the old frame: RMSE against the stock 4.09 to 4.10. Faithful keeps the blades. Check other late-pass objects with the same rule (hedge squares at (10653..10656, 9403) differ the same way, boxes (655,619,701,658), (786,702,851,720)).
4. **P3, nearest at every zoom.** `fix-zoom-filter` is already on in `faithful-cosmetic`. Zoom 1.5 centre crop, Laplacian variance, stock filter 624 against nearest 5088 (zoom 0.5: 126 against 1387; 0.75: 411 against 2546; 1.25: 667 against 4418; 2.0: 558 against 6577): the stock filter is what makes zoomed pictures look weird. Note that nearest at a fractional zoom (1.25, 0.75, 1.5, 1.75) gives unequal pixel widths (aliasing shimmer); that is the price of nearest and the owner asked for it.
5. **Client window of another size is not a filter problem.** The client path equals the offscreen picture pixel for pixel; a 1920 by 1080 frame of `r_ero_c` is the 1280 by 720 frame plus more world around it (centre crop mean absolute difference 0.000). A window never scales the picture. What the owner's own crops show is his viewer's enlargement (see the roadmap entry): 29.webp is the old frame at 3.00 times, 27.webp today's frame at 2.86 times (a non-integer factor, uneven pixel widths, which looks more aliased), both lighter than the PNG by 15 to 24 levels (a colour-managed viewer). Suggest he views the PNG at an integer factor (2, 3, 4, 5) in nearest mode, or we give the client an integer `--window-scale`. The side-by-side images sent for the permission email at 0.75 (Lanczos, JPEG) are blurrier than any frame; keep them 1:1.

Not better in the old frame (do not bring back): the garage roof and wall of the building in the lower left and the fence block in the upper left (round 3 cut-away; the stock agrees with today there: mean abs difference 3.6 and 1.4 against 47 and 42); about 70 squares lack their later floor overlays (`floors_overlay_street_01_*`, `floors_overlay_tiles_*`), wall siding layers (`walls_house_clapboard_*`), wall notices and counter overlays that today draws.

Open, not found: "more visible shadows under the grass". The grass crop (470,200,640,330) is pixel-identical in the old frame and in today's faithful (0.001) and the stock differs by 1.24; dark share, 2nd and 5th luma percentile are the same (36.7 and 43.7 old and today, 36.8 and 43.8 stock). Only the blend-off cosmetic picture differs (darker specks: 31.8, 39.2), which reads as noise, not as shadow. Ask the owner to mark a spot.

## Render switches: what is left (implementer, 2026-11-05)

- The player default (`faithful-cosmetic`) late pass, ground cover and blend choices wait for the section "From the committed HEAD renderer" (not written when this was done). The renamed switches are `extra-late-pass-bilinear`, `extra-late-pass-shift` (the investigator's notes above call them `quirk-late-pass-*`) and `extra-ground-cover-behind-objects`; all three are off in every profile, so the player default is nearest everywhere, with the 1/6 final blend on.
- E5 and E6 (tree fade and outline) need the fade zone measured (question R-tree for a spec writer); E7 (character shadow) needs characters drawn. No switch is declared for them yet.
- Faithful with the late-pass extras on improves RMSE, SSIM, changed share and the thin-line score in every scene but raises the stray score in some (`r_int_house_b2` 52.1 to 186.6 over its limit 52.1; `r_ero_c`, `r_int_items_b3`). Owner or coordinator: accept new limits for those scenes, or keep the extras out of `faithful`.
- A blend strength leaf (1/6 now; the investigator tried 1/8 and 1/12) is cheap: one uniform in the final pass. Not added.
- An integer `--window-scale` for the client (nearest at a fractional zoom gives uneven pixel widths) is not built.
- The settings file for the render side resolves with the render registry alone; one registry of every owner's switches is still to build (a `pzr-settings.toml` naming a sim switch fails today in `resolve_render_settings`).

## From the committed HEAD renderer (investigator, 2026-11-05; pictures in `.local/renders/head_vs_now/`, frames and scratch builds in `.local/head_vs_now_work/`)

**Does the committed code reproduce the old look? Yes, exactly.** `git reflog` has a dangling checkpoint `88f3d09` (2026-11-04 03:14, now protected by the local branch `owner-checkpoint-0314`) and `38227c5` (HEAD, 19:03). Between the two the render crates differ only by line endings (`git diff -w --ignore-cr-at-eol` is empty for `render-shared`, `render-vanilla`, `assets`, `erosion`, `world`); the other differences are rustfmt reordering and docs. Both were built (worktrees `.local/worktrees/early` and `.local/worktrees/head`, own target directories) and rendered on 32 shots: 88f3d09 against HEAD, total absolute difference 0 on all 32 frames. HEAD's `r_ero_c` equals `.local/engine/erosion_a/r_ero_c.png` pixel for pixel (maximum difference 0), and HEAD's `r_doorway` and `r_int_house_a` equal `.local/engine/interior_before/` (0); `interior/` (19:16) differs from them by 0.014 and 0.063 mean. Only `r_ero_b` differs from erosion_a (0.475, one spruce at (1024,0,1152,208) that the 02:03 build did not have). So HEAD is the old look; the owner's pictures can be regenerated at will from the worktree.

**What HEAD does that today does not (draw order).** HEAD draws every sprite in one depth-tested pass in square order (a sprite meeting pixels of the west tile paints over them: `WestTileIsTop`). Windows, doors, curtains and "translucent" furniture such as the pallet and the telephone are not special. Today (`pass_of` in `crates/render-shared/src/world/passes.rs`, `in_pass_order` and `place_sprites` in `frame/build.rs`, `LateOverOwnTile`/`LateWhereNearer` in `tile_pipelines.rs`, the second loop in `renderer.rs`) these objects go in a late pass after the whole level, tested against the depth the ordinary sprites wrote and writing none. That is the stock's order (objects.md T1) but it is not what HEAD's picture does.

**Why HEAD's crate is clean and today's is not (measured, region (835,240,965,320) of `r_ero_c`; the crate silhouette is 4,126 pixels).** The crate sprite itself, its edges, its colours and its staircase are the same in HEAD and today (the north-west edge has 30 one-pixel steps and a run-length deviation of 0.51 in both; the changed pixels are only grass). What differs is grass over the crate:

| Picture | grass pixels over the crate | changed pixels on its outline band |
|---|---|---|
| old frame = HEAD = 88f3d09 | 97 (2.4 %) | 63 |
| today default (`faithful-cosmetic`, also `faithful`) | 245 (5.9 %) | 134 |
| today + late bilinear + shift (stock-like) | 275 (6.7 %) | 191 |
| stock | 277 (6.7 %) | 193 |
| today + `extra-ground-cover-behind-objects` | 0 | 0 (but the tuft in front of the left end is gone too) |
| today + translucent objects in the ordinary pass (proposal below) | 97 | 63, pixel-identical to HEAD (0 pixels differ by more than 10) |

In the late pass the crate is tested against the depth the grass left. Faint blade pixels (alpha 16 of 255, almost invisible) of the squares south of it write depth nearer than the crate, so a crate pixel under each is discarded and the ground shows through: the "bleedthrough", plus a few blades that stand in front (the small V on the top, a blade across the middle). HEAD paints the crate in square order, the blades after it blend over it by their own alpha, a faint pixel changes nothing. So the owner's "jagged and bleedthrough" is not the sampler (the earlier proposals all concerned the sampler and did not touch the pass), it is the late pass; and `extra-ground-cover-behind-objects`, which is off in every profile, was never turned on in the player default.

**Every change from HEAD to the working tree that touches sampling, order or blending** (each rendered with the settings of the 02:16 binary, `--profile faithful`/`faithful-cosmetic` and `--setting`; the "default" is `faithful-cosmetic`; numbers are mean absolute difference to HEAD in the region, `r_ero_c` window (880,60,1010,200), electrical box (960,160,1000,215), crate, `r_int_house_a` telephone (548,101,600,140)):

| Change (files) | Default | Crate | Window, electrical box | Telephone |
|---|---|---|---|---|
| Late pass: furniture, translucent objects, windows, doors, curtains after the level (`passes.rs`, `build.rs` `in_pass_order`, `tile_pipelines.rs`, `renderer.rs`; `WestTileIsTop` removed) | on | cause of the blades (above) | 0.003 and 0.000 (these are late in HEAD's picture too, because they never overlap grass there) | order differs, sharpness equal |
| Late-pass bilinear read (`tile.wgsl` `sprite_colour_shifted`, vertex flag) alone | off (`extra-late-pass-bilinear`) | 0 | 0 | 0 |
| Late-pass shift 0.44 px (`vertices.rs` extra row and texel offset, `LATE_PASS_SHIFT_PIXELS`) alone | off (`extra-late-pass-shift`) | 0 | 0 | 0 |
| Both together | off | 2.91 (softer: Laplacian variance 1089 against 1203, edge pixels 191 against 63) | 0.62 and 2.55 (variance 1014 against 1157; 2504 against 3141) | variance 692 against 1140 |
| Ground cover writes no depth (`CoverIsAbsent`/`CoverIsPresent`, `ground_cover_writes_no_depth`) | off (`extra-ground-cover-behind-objects`) | 1.04, removes all blades over it | 0 | 0 |
| Final-pass blend 1/6 (`final_pass.wgsl`, now a run-time rule) | on | same as HEAD | same | same |
| Zoom filter (`final_pass.wgsl` `nearest_world_pixel`) | nearest in the default | none at zoom 1 | none | none |
| Objects on tables lifted `2 h` pixels (`build.rs` `lifted`, objects.md P2) | on | none | none | 2 pixels higher; aligned, its sharpness is HEAD's (Laplacian variance 3360 against 3379) |
| Depth holes closed, exact ties (`close_depth_holes`, tie bias, `faint_tie_bias_levels`) | off or tiny | 0 | 0 | 0 |
| Tree single depth (`single_depth`, `tile.wgsl`) | on | none | none | none; `r_ero_b` spruce box 2,948 pixels changed against HEAD, 904 with `quirk-tree-single-depth=false` |
| Cut-away, roof cut, door skins, collapse, near-player fade 0.66 alpha (`cutaway_plan`, `cutaway_look`, `cut_walls_down`) | on | none | none | none; these are the two big differences in `r_ero_c` ((0,352,608,720) and (0,64,256,304)) and the same blocks in `r_doorway`, `r_house_out`, `r_int_house_a` |
| World source moved to `pz-world` (`RenderWorld`; `source.rs`, `erosion.rs` deleted) | on | none (sidecar squares around the crate identical) | none | 70 squares differ in `r_ero_c`, 18 in `r_ero_b` (floor overlays HEAD lacks) |

Whole frame, HEAD against today's default: `r_ero_c` 13.3 mean, of which 99 percent is the two cut-away blocks; outside them the only differences are the crate, the hedge and plant squares (4,600 pixels) and a few faint pixels. Grass (no objects): the grass crops (470,200,640,330), (300,10,700,100) and (40,300,400,520) of `r_ero_c`/`r_ero_b` are pixel-identical in the old frame, HEAD and today; the dark share, the 2nd and 5th luma percentile and the local contrast at scales 1, 2 and 4 are equal (for example (470,200,640,330): dark below 40 3.17 percent, p2 36.7, p5 43.7, local contrast 8.69/11.83/13.64, in all three; the stock 3.11, 36.8, 43.8, 8.79/11.89/13.66). Overlapping tufts are blended with `SrcAlpha/OneMinusSrcAlpha` in square order with no shadow or darkening pass, in HEAD and today alike; a square holds up to six ground-cover sprites (786 squares one, 514 two, 119 three). The only picture with "different" grass is blend off (p2 31.8, dark share 5.4 percent): speckled, not shadowed. **Ask the owner for a spot**: the one place where the stock is darker than both HEAD and today is the tall grass at the right of `r_ero_c` (1000,300,1270,420): dark share 5.24 against 4.56 percent, Laplacian variance 2,766 against 1,789; `.local/renders/head_vs_now/fullframe_diff_r_ero_c_HEAD_vs_stock_x4.png` shows it.

**Proposals (code level).**

1. **DONE 2026-11-05 (implementer; switch `fix-furniture-in-ordinary-pass`, Q115, kind `Cosmetic`, see fixes.md and the roadmap entry): New switch, on in `faithful-cosmetic`: translucent objects keep their square order** (name for the settings owner: `faithful.render.cosmetic.furniture-in-ordinary-pass`, slug `extra-furniture-in-ordinary-pass`, `RenderRules::translucent_objects_are_ordinary`). One line of code: in `pass_of` (`passes.rs`) a tile whose geometry is `Translucent` no longer counts as late, so only windows, doors, curtains and the near-player fade (alpha below 1, `place_sprites`) stay in the late pass. The rule has to reach `pass_of` (the world side that sets `DrawnSprite::pass` and `ObjectSprites::pass`), or `place_sprites` can map `Late` to `Ordinary` for sprites whose object kind is not see-through. Tried in a scratch copy of today's tree (`.local/worktrees/now-copy`, environment variable instead of a rule): crate region 0 pixels differ from HEAD, window, electrical box and small window 0.009, 0.000, 0.000 against HEAD, whole `r_ero_c` outside the two cut-away blocks 70 pixels differ from HEAD (the hedge and plant squares go back to HEAD too). Cost against the stock (RMSE percent of the frame): `r_ero_c` 4.09 to 4.12, `r_doorway` 4.01 to 4.03, `r_house_out` 15.25 to 15.26, `r_int_house_a` 5.07 to 5.04 (better). Round 2 and 3 content (cut-away, doors, stairs row, door skins) is untouched: those need the late pass only for windows, doors and curtains. Faithful keeps the stock order (the harness limits are measured with it). Switching the whole late pass off is worse: `r_int_house_a` windows and doors change (2,100 pixels), so do not.
2. **Keep `extra-ground-cover-behind-objects` off.** It removes the blades across the crate but also the tuft HEAD shows in front of its left end and changes 4,644 pixels of `r_ero_c` (bushes and hedge squares) that the owner did not ask for; proposal 1 gives HEAD's picture there.
3. **Keep late bilinear and shift off in every profile.** They are what makes today's stock-like frames softer (window 0.62, electrical box 2.55, small window 3.44 against HEAD; alone each does nothing). With both off the window, electrical box, small window and grass of today's default are pixel-identical to HEAD (0.003, 0.000, 0.000, 0.000).
4. **The crate outline is as stair-stepped as it was.** HEAD's staircase equals today's; nothing in the sampler makes it smoother except the stock-like blur, which the owner does not want. What read as "jagged" next to the old frame is the blades cutting the outline (63 against 134 changed pixels), and, in the owner's own crops, his viewer's non-integer enlargement (`.local/renders/old_vs_now/` notes). If a smoother crate is wanted later it is a separate cosmetic (edge anti-aliasing of the silhouette), not a regression to fix.
5. **Telephone**: sharper than it looks. Aligned by two pixels its Laplacian variance is HEAD's; it sits 2 pixels higher because today lifts objects on tables (objects.md P2: the stock puts it about one pixel higher than HEAD), which is a content improvement to keep. The stock-like bilinear and shift would lose half its sharpness (1964 against 3379).
6. **Tree single depth** (`quirk-tree-single-depth`, on in every profile) changes the `r_ero_b` spruce against HEAD (2,948 pixels, 904 without). HEAD's tree looks like the stock's in the crown; check the quirk's effect on it before the owner sees `r_ero_b` (not investigated further here).

How to regenerate HEAD's pictures: `git worktree` `.local/worktrees/head` (detached 38227c5) built with `CARGO_TARGET_DIR=.local/worktrees/head-target` (`.local/config.toml` and `.local/cache` are symlinks to the main tree's); the binary is `.local/worktrees/head-target/release/examples/vanilla_offscreen`. `.local/worktrees/early` is 88f3d09 with its own target; `.local/worktrees/now-copy` is a scratch copy of the working tree of 02:20 with the two environment-variable experiments (`PZR_NO_LATE_PASS`, `PZR_TRANSLUCENT_ORDINARY`), not for commit.

## `pz-net` server role: after the replay stub (implementer, 2026-11-05; what the vanilla-client smoke test left)

The stock client joins the replay stub (`crates/net/examples/stub_server`), passes the login, enters the game and stays 60 s (harness
`net_stub_client`, `net_stub_bot`). The stub has no world. Next work items, in the order the client asks for them:

| Task | Role | Depends on | Notes |
|---|---|---|---|
| Answer 297 (radio sync, every 3 s) | spec writer, then implementer | `protocol.server.unanswered.001` | 22 in the first minute; the stock server's answer is not in cap12 |
| Answer 198 and 144 (Lua client and global object commands) | implementer | server Lua (`pz-server`, step 6.x) | needs the server-side Lua environment; today they are counted `unanswered` |
| Answer 51 (zombie request), 61 (animal request), 134 (container items), 301 (game entity) | spec writer, then implementer | `pz-sim`, `pz-world` | the stub sends no zombies (empty list every 2.2 s), no animals, no container contents |
| World state after the connect: 144 objects, 197 tile objects, 199 mod data, 200 changes, 125, 129 | spec writer, then implementer | `protocol.server.worldstate.001` | the stub sends none; the stock client showed the recorded house without them |
| Implement `ServerContent` from `pz-world` and `pz-sim` and retire `replay_content` | implementer | M2 world and sim | the trait is the seam (`crates/net/src/server/content.rs`); keep the replay tests as the oracle |
| Several players at once | implementer | the above | every player of the stub gets the recorded online id 0 and the recorded character; two clients at once are not tested against the stock client |
| Refusals through the real connect screen | harness author | client lock | send each L12 text to the stock client and read its message; only the Rust client was checked |
| Chunk answers for coordinates with no data (42, 44) | spec writer | `protocol.server.chunk-missing.001` | the stub sends the smallest recorded chunk; the stock client accepted it |
| Edge for `pz-server` | none | | `xtask/src/allowed.rs` already lets `pz-server` depend on `pz-net`; nothing to change |


## Waiting for the owner: major gameplay (owner, 2026-11-05)

The owner wants to be awake and aware before any implementer starts on a major gameplay system: zombie behaviour and pathfinding,
combat and the body systems in `pz-sim`, vehicles, animals, the crafting executor, and similar. While the owner is away, agents do
research only for these (specs, oracle measurements, probes, models and checkers), plus renderer, Lua runtime and tooling work and
cleanup. The research queue to finish first: sound and hearing, vehicles, skills and traits, loot spawning and item decay, animals,
zombie spawn and migration, fluids, fire and electricity, per-square light at night (needs the stock client). Implementation tasks
for these stay listed here as "waiting for owner" until he says to start.


## pz-data split (owner, 2026-11-05; after all engine-changing work) - DONE 2026-11-05

**Done 2026-11-05: all 18 steps (S0, A1 to A4 with A4 dropped, B1, C1 to C11, D1).** `pz-data` is the thin core (3,921 lines in 27 files), the kind crates are `pz-data-{items,vehicles,characters,appearance,entity-scripts,presentation,maps,tiles,options,text}` and `pz-content`; the workspace has 44 members (43 under `crates/` plus `xtask`). The table below is the plan as it was; `docs/design/data-split.md` has the corrections of every step and the last gate numbers (roadmap entry of D1).

Design: [data-split](../design/data-split.md). Not to start until every task that changes the engine is done (the steps edit `crates/data` and all its callers, `Cargo.toml`, `xtask/src/allowed.rs` and the architecture table). One agent per step, gates in the design page.

| Task | Role | Needs | Notes |
|---|---|---|---|
| Split `pz-data` (46,898 lines) into a thin `pz-data` core (about 3,900 lines) plus `pz-data-items`, `-vehicles`, `-characters`, `-appearance`, `-entity-scripts`, `-presentation`, `-maps`, `-tiles`, `-options`, `-text` and `pz-content` (mod discovery, Lua file order, the aggregator of all catalogs); gameplay rules go to `pz-actors` (dressing and hair choice, trait exclusion), `pz-world` (spawn draw, zombie-free noise; the sprite grid stays, step A4 dropped), `pz-items`, `pz-vehicles`, `pz-core` (`SeedRandom`). 18 steps: S0 data gate tool (`data_gate.py`), A1 to A4 rules out, B1 lift shared helpers, C1 to C11 one crate per step (C1 `pz-content` first), D1 cleanup and docs. Gates per step: clippy, check-deps, check-tree, test counts, data gate byte-equal, the touched harnesses with `--fresh`, plus the world gate and render gates when `pz-world`, `pz-erosion` or `pz-render-shared` change | implementer (S0: harness author) | all engine work done, owner answers to the design page's section 8 (crate count 44 or fewer, `pz-content` against a light `pz-mods`, aggregator placement, shared content-source type) | 33 crates become 44 (41 with the three merges the page lists); 21 harness scenarios, three probe binaries (8,484 lines) and about 15 docs change paths |

Owner decision (2026-11-05): agrees with the `pz-data` split design in `docs/design/data-split.md` (44 crates, the full list). It still waits until all engine-changing work is done.

Owner request (2026-11-05): tidy `crates/erosion` layout. Small modules carry a folder of their own just for `tests.rs`; put tests inline in the module file when module and tests are small, keep a separate test file only where the tests are large, and propose the same rule for the other crates in `docs/dev/conventions.md`. No behaviour change (test count equal, erosion harness and data gate equal). Runs between data-split steps (right after B1, before C1) because both touch the tree the gates hash.

Owner decision (2026-11-05, generated tables): tables that a committed script regenerates byte-identically are gitignored and made by `python3 tools/regen_tables.py` (checked with `--check --twice`); measured or hand-written tables stay committed. `spec/data/traits-professions.tsv` is now in the ignored set (install names and costs; the measured effect column lives in its generator). Done 2026-11-05 (data-split step D1): the Rust test helpers that read case files now name the path and say `python3 tools/regen_tables.py` when a case file is missing; they share `pz_probe_kit::sim_cases::case_lines` (`crates/sim/tests/scenario/mod.rs`, `crates/actors/tests/sim_cases/scenario.rs`, `crates/items/tests/sim_cases/main.rs` call it).

## Decisions made by the assistant under the owner's delegation (2026-11-05)

The owner delegated several open decisions ("just use what you would want / think is best", 2026-11-05). Each was decided by the assistant under that delegation, with a one-sentence reason; the owner can reverse any of them. Where each is reflected:

| # | Decision | Reason | Reflected in |
|---|---|---|---|
| 1 | Q158: kept, reworded "A bandage whose life has run out keeps the health, healing and pain effects of a new one"; the infection side is Q165 | content can observe it, so the compatibility rule keeps it | `docs/parity/fixes.md` (Q158) |
| 2 | Q164 (infection chance per update), Q165 (dirty bandage on a dry wound protects nothing), Q166 (infection level has no effect): kept as quirks in the faithful profile (default); each stays a candidate for a Fix switch later, not built now; a Q164 switch would have to be engine-level and must not make mods or data work here but not in vanilla | the compatibility rule; the effects are measured and nothing needs fixing yet | `docs/parity/fixes.md` (Q164, Q165, Q166) |
| 3 | Q125 (father passes on almost nothing in animal genes): kept; candidate Fix switch, off by default | fixing it changes the stock breeding outcome | `docs/parity/fixes.md` (Q125) |
| 4 | Q160 to Q163 (clothing): kept as already set; the cause of Q163 is the item's fall chance rule F1 | nothing changes; the cause is now cited | `docs/parity/fixes.md` (Q163 row), `spec/sim/clothing.md` |
| 5 | Section 7 of the data-split page (one shared content-source type) and its open questions 3 to 6 (lighter `pz-mods`, `pz-prepare` binary, computed recipe views) are deferred until `mods_load_baseline` has a real engine side (roadmap 6.4); `pz-prepare`, when built, lives in `pz-content` | their gate needs that engine side | `docs/design/data-split.md` (section 7) |
| 6 | Moveable pickup and placement (`sim.moveables.rules.001`): measure with the stock client by oracle (clean track), not a Track P port; queued after the client lock is free | keeps the work on the clean track | `spec/QUESTIONS.md` (that entry); first task below |
| 7 | Lua-visible API sections in specs: keep as `docs/parity/spec-guide.md` and `docs/clean-room.md` say (names and signatures only); the complete generated API list is never committed (it stays in `.local`) | already the rule; confirmed | `docs/parity/spec-guide.md`, `docs/clean-room.md` (unchanged) |
| 8 | LuaJIT patches: `crates/lua/luajit-patches` is canonical (`build.rs` reads it); `spikes/luajit-patches/patches` stays a mirror while the spike `build.sh` reads it; the stale "seven-patch" sentence now gives the real count (44, 0001 to 0044) | one source of truth, no behaviour change | `docs/design/lua.md` (step 2.8 paragraph) |
| 9 | Switch kinds: the `Extra` kind is accepted as defined in `docs/design/engine-settings.md` (off by default in `faithful`, selectable in `faithful-cosmetic` and `clean`). Recommendation only: an integer-only `--window-scale` by default, a clear message for fractional values, and an explicit `--window-scale-fractional`-style opt-in; not implemented | extras give players options without touching parity; fractional scaling gives uneven pixels | `docs/design/engine-settings.md` (Profiles), `docs/dev/running-the-client.md` ("Open choices") |
| 10 | Atlas memory (8192 by 8192, 335 MB of video memory): choose the atlas size from the adapter's limits and the free video memory, with a smaller canvas margin as the fallback; recommendation only | avoids failing or wasting memory on small GPUs | `docs/dev/running-the-client.md` ("Open choices"), second task below |

Tasks queued by these decisions (nothing is built):

| Task | Role | Depends on | Notes |
|---|---|---|---|
| Moveable pickup and placement rules by oracle (`sim.moveables.rules.001`) | spec writer / harness author, Track C | client lock free | stock client run (`client_motion.py`): pick up and place 30 chosen sprites with a hammer, a crowbar and bare hands; record the action time and the resulting item; no Track P port |
| Choose the atlas size from the adapter limits and free video memory | implementer (render), small | none | smaller canvas margin as the fallback when the 8192 square does not fit; check against the numbers in `docs/performance/client-frame.md` and the render gates; no change to the picture on the owner's GPU |
| Integer-only `--window-scale` with the explicit fractional opt-in | implementer (client), small | owner agrees | recommendation of decision 9 |

Dependency-table tidy done with these decisions: the `docs/design/architecture.md` rows of `pz-sim`, `pz-lua-api`, `pz-server`, `pz-client`, `pz-render-shared`, `pz-render-vanilla` and `pz-probe-kit` now list the edges of `xtask/src/allowed.rs` and the manifests. `lua-ports` was removed from the allowed rows of `pz-client` and `pz-server` (never a dependency; `cargo check -p pz-server` builds). Still allowed without a manifest edge, left as planned edges: `pz-vision` for `pz-sim`, `pz-zombies` and `pz-lua-api`; `pz-core`, `pz-entities` and `pz-sim` for `pz-net` (they come back with replication); `pz-core` for `pz-save` and `pz-settings`.

Decisions made by the assistant under the owner's delegation (2026-11-05, second batch; the owner can reverse any):
- Navigation quirks (full-square thumpable diagonals, position-dependent long zombie routes): kept in the faithful profile; the parity bar for the zombie route is "same length in about 95 percent of long routes, never shorter than the rule", to be tightened once the Rust path finder exists and its disagreements can be compared route by route.
- Physics: recommendation accepted as the working plan: a thin `pz-physics` crate over Rapier (zombies stay out of the rigid-body world; only ragdolls become bodies), decided only after a throwaway spike reproduces CarNormal acceleration and braking, the kerb pin, the overlap spawn, the vehicle impact fractions and a cone-twist joint (spike lives outside crates/). No Track P read of the JNI surface: measure the installed library by oracle only. The `PZR_CLIENT_LOCK_POLL_S` change in tools/oracle/screens.py is accepted. Follow-up client runs (rollover, wall wedge, slopes, water, trailers, zombie piles, high-speed wall hit, top speed on a long road, full turning circle, packets 71 and 72 capture) are queued behind the lighting agent's client use.
