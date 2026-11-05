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
| `fix-sprite-strays` scan and patch | implementer | settings crate | detect depth-picture holes (Q070: hole is alpha 0 in the depth picture), default on in faithful-cosmetic |
| Step 4.4 remaining moves, render `build.rs` split and `WorldView` | implementer | nothing urgent | cleanup backlog; only when a trigger fires |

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

Update (2026-11-04, owner): the multithreading spike above now decides only the HANDLE SHAPE (it must survive migration, as insurance) and measures the
extension's potential; the baseline is built as threaded as the original. Add a spec-writer item first: thread dump of the running stock
client and server (thread names, busy time, what each does) into `docs/design/native-subsystems.md`, so the baseline copies the original's layout.
