# Pre-release replacement of ported and source-informed code

Status: inventory of 2026-11-11 (auditor, read-only: grep and reading of the ledger, `spec/PROVENANCE.md`, the roadmap log, the queue and
`crates/`; no cargo, no stock run, no window). Owner decisions that make this list: the rule of `docs/clean-room.md` (a Track P piece is
marked `origin: ported`, kept separable, and needs TIS's permission or a rewrite on Track C before anything is made public) and the two
Track P decisions on record (2026-11-03: Track P allowed; 2026-11-11: Track P for lighting, "renewed" for rounds 2 to 4).

## Purpose and the release gate

`docs/clean-room.md` says: before anything is made public, each Track P piece needs TIS's permission or must be rewritten on Track C, and
the owner asks TIS as soon as the project looks good enough to publicise, not when it is release ready. This file is the list of what
that gate has to look at, in the order a rewrite should take, with what a clean rewrite needs. It also lists sessions that wrote
Track C work after seeing source by accident or by a narrow read, so the owner can judge them.

Counts (2026-11-11):

| What | Count |
|---|---|
| Ledger rows with `origin` exactly `ported` | 15 (12 with code, 3 with no code: unspecified) |
| Ledger rows whose `origin` is `clean (...)` with a class E read recorded | 50 of 52 `clean (...)` rows (2 are oracle-only notes); spec side, the two-sided method |
| `spec/PROVENANCE.md` lines `class E read: yes` | 152 (about 140 entries; nearly all spec-writer entries) |
| PROVENANCE entries marked `track: P` | 4 (the number-format patch and three lighting rounds) |
| Ported folders in `crates/` | 2 (`light/src/logic/ported/`, `renderer/shared/src/logic/lighting/ported/`), 806 lines in 7 files |
| Ported code outside a `ported/` folder (see "Looks like a clean-room problem") | about 15 files and 2 shaders |
| LuaJIT patches with `ORIGIN ported` | 1 of 48 (0046); 47 `clean` |
| `pz-lua-ports` (the Track P crate for shipped-Lua ports) | exists, empty: nothing to replace |
| Ledger rows with status `source-only` | 596 (not implemented by status); 127 `implemented` or `verified` rows carry "source only" for part of the rule in their notes |

## The table

Order: 1 is replaced first. The order is by how little it takes (spec exists, oracle numbers exist, small surface) and then by how
often a player sees the result. Items 1 to 4 can start at once; item 5 needs new oracle measurements first (marked source only in the
spec) so its spec job starts at once and its implementation follows.

| # | Item | Files (crate paths) | Ledger rows | What source read it came from (paths in words only) | Spec a clean implementer uses | Status of a clean rewrite |
|---|---|---|---|---|---|---|
| 1 | Roof pieces lit with the sky ambient grey, not the square's light | `plugins/runtime/renderer/shared/src/logic/lighting/sprite_light.rs` (`LitAs::Ambient`), `sky.rs` (`SkyColours`), `plugins/runtime/light/src/logic/sky_light.rs` (`ambient_light`), `renderer/vanilla/src/shaders/tile/sprite_light.wesl` | `render.lighting.draw.012` | Round 3 of 2026-11-11: the renderer's sprite lighting and the sky settings (class E, list in the gitignored `.local/class-e-reads/lighting-2026-11-11b.txt`) | `spec/render/lighting-draw.md` LD6 | Spec exists. Oracle numbers exist: roof pixel error 0.25 levels (`r_indoor`), 0.5 (`r_co_night_a1`), 2,166 tiles with the property from the install's tile data. Cheapest: one rule on a data property |
| 2 | Wall pieces: corner piece as two halves, door frames and the south-east post lit as walls, the 4.5 percent nudge, six colours in the shader | `plugins/runtime/light/src/logic/ported/corner_piece_light.rs`, `ported/mod.rs`, `light/src/logic/wall_light.rs` (outside `ported/`), `renderer/shared/src/logic/lighting/sprite_light.rs` (`lit_as_named`), `renderer/vanilla/src/shaders/tile/sprite_light.wesl`, `vertices.rs`, `tile_pipelines.rs` | `render.lighting.draw.009`, `.010`, (`.002`, `.001`, `.004` are `source-only` in the ledger but the code implements them) | Round 4: the three shapers that spread a wall's four colours, the square's wall lighting functions, the cell renderer's wall pass (`.local/class-e-reads/lighting-2026-11-11c.txt`) | `spec/render/lighting-draw.md` LD2 (corrected), LD17, LD18 (not derived) | Spec exists. Oracle numbers exist: stock vertex colours of every listed square in runs `lt4-dark`, `lt4-indoor`, `lt4-conight`, `lt4-E/-N/-W`, `lt4z-*`; wall region error 10.0 to 3.4 (`r_light_dark`), 4.35 to 1.5 (`r_co_night_a1`); nudge confirmed by the pictures (1.51 with, 2.79 without). Door leaf and window are square-coloured: the stock wins over the source, so the spec is oracle-first here |
| 3 | Room switch picture and power rule (a room switch drawn while it is off and power reaches it; a lamp while it is on) | `renderer/shared/src/logic/world/lamps.rs`, `light_lamps.rs`, `plugins/simulation/world/src/logic/object_state/initial.rs` (lamps start on), `renderer/shared/tests/object_states.rs` | `render.lighting.switch.010`, (`render.light.switch.001` implemented, "condition for lit is source only") | Round 4, and the earlier spec writer's reads for the switch condition (2026-11-03, 2026-11-08, lists in `.local/class-e-reads/`) | `spec/render/lighting-switches.md` LS-S1 to LS-S8, "As built, round 4" | Spec exists. Oracle numbers exist: 4,482 listed switches in every stock sidecar agree with the rule (lamps 989 shown, room switches 446 shown, none against it). The rule is data-driven and fully measured: a clean rewrite is only a re-implementation |
| 4 | Lamp and lit-room sources: tile light data to colour and radius, octagon fall-off, line of sight between source and square, grid power round the building, street lamps at night, room light fill and spill, the light cache | `plugins/runtime/light/src/logic/source.rs`, `source_field.rs`, `renderer/shared/src/logic/lighting/lamp_sources.rs`, `level_facts.rs`, `renderer/shared/src/logic/world/lamp_field_cache.rs`, `light_facts.rs` | `render.lighting.source.015` (and `.010`, `.011` source-only, not built) | Round 3 (the lighting engine's Java side: sources, torches, room lights, power) and the whole-lighting reads of 2026-11-08 by the spec writer (`.local/class-e-reads/lighting-2026-11-08.txt`, `-2026-11-11b.txt`) | `spec/render/lighting-sources.md` LT1 to LT6, `lighting-switches.md`, `lighting-grid.md` LG1 to LG4 | Spec exists. Oracle numbers exist: 20 states of `r_lt_switch` (run `lt-e8`, 346 squares each), mean error 40 to 6 levels, 84.7 percent of squares exact; LT2 33 of 33 squares; 328 rooms and 408 lamps for LS-S5. The room light's spill off the straight line is a fit (D211, exact on 14 of 15 windows) and has no rule yet: the rewrite should either find the rule by measurement or keep the fit as fitted (`docs/parity/fitted-constants.md`) |
| 5 | The vision polygon (the darkening cone and its hard shadow behind walls, drawn at half resolution), its mask keys in the held canvas, `viewConeOpacity` | `renderer/shared/src/logic/lighting/ported/` (`mod.rs`, `vision_shadow/{mod,casters,cast,geometry,raster}.rs`), `renderer/shared/src/ecs/systems/{cast_vision_shadow,read_shadow_casters}.rs`, `types/vision_casters.rs`, `renderer/vanilla/src/vision_polygon_pass.rs`, `shaders/vision_polygon.wesl`, `renderer/window/src/scene_thread.rs` (the per-pass cast), `plugins/core/options/src/ecs/resources/lighting_options.rs` | `render.vision.dark.005` (and `.006`, `.008` source-only, not built) | Round 2 and rounds 3 to 4 (`.local/class-e-reads/lighting-2026-11-11.txt`): the vision polygon module (how casters are collected, how a shadow is built behind a segment, the cone fan, the half-resolution mask), the lighting engine's vertex-colour hand-off, the floor shading classes; the polygon shaders of the install read as data (class A) | `spec/render/vision-darkening.md` VD1 to VD10 and the addendum "The polygon as built" (VD7 corrected) | Spec exists. Oracle numbers exist: 0.922 inside the shadow, a 4 pixel hard edge, 93 percent agreement of the shadowed floor pixels in `r_lg_vp`, 39 of 39 squares black at 8.5 squares and more (VD9), 1,266 seen squares at multiplier 1 (VD2 to VD4). **Source only, no oracle**: the reach of 70 squares, the tree on the player's square, the skipping of walls at the loaded area's edge. These three need a stock scene each before a clean rewrite (long corridor, a tree on the start square, the loaded edge). Largest item (806 lines in `ported/` plus the pass and shader) |
| 6 | The shared vision crate's rule set: the line of sight stepping and edge rules, the cone value terms and smoothing, the near circle, the seen memory and its save/restore, the server block | `plugins/simulation/vision/src/logic/{step,line,block,field,objects,cone,memory,server,viewer,look,client}.rs` | `render.vision.los.line.001`, `render.vision.cone.value.001`, `render.vision.circle.001`, `render.vision.seen.save.001`, `sim.vision.server.001` (all `origin: ported`; the crate itself is a separate package, so it is separable) | Spec writer of 2026-11-06 (Track P for the rules read from class E, paths in `spec/PROVENANCE.md`); the implementer of 2026-11-05 worked from the spec only | `spec/render/vision.md` V1 to V38, `spec/sim/vision.md`, `docs/design/vision.md` | Spec exists. Oracle numbers exist for most: line rule 98.09 percent of 28,594 squares (the native boundary rule is not derived), cone 74.7 degrees (4 facings), near circle 3.5 and 16 tiredness levels, look angle 9,177 updates, the look-lag series; V35 to V38 are already rewritten as measured rules by later Track C work. **Source only**: restore of the seen memory on load (V20), the 96 by 96 server block, the trait terms of the cone and circle. Lowest risk of the vision items: the replacement is mostly done by oracle rules; what remains is to change the ledger origin once a spec writer confirms every remaining rule has an oracle row |
| 7 | `string.format` digits of `%e %E %f %g %G` in double arithmetic (patch 0046, files `lj_numfmt_ported.c` and `.h`) and the Python model that is a translation of the same arithmetic | `crates/libs/lua/luajit-patches/0046-ported-number-format-digits.patch`, `crates/libs/lua/tests/number_format.rs`, `tests/oracle/lua_vm/numfmt_model.py` (a translation, outside `crates/`) | `lua.vm.format.fixed-general.001` | Spec writer of 2026-11-05: the game's string library format routine and the Lua VM's rounding and power helpers (paths in `spec/PROVENANCE.md`); the implementer of 0046 did not read source | `spec/lua-vm/number-format.md` F1 to F9, expected tables `spec/lua-vm/expected/number-format.tsv`, `format-grid.tsv`, `math-results` | Spec exists but is itself the arithmetic (what the rule is: repeated multiplication by ten, ties to even, the game's noise), so a fresh implementer who reads it is working from a source-derived description. Oracle numbers exist: 6,531 of 6,531 strings, 3,772 recorded strings. Cleanest replacement: owner asks TIS to allow it (it is the game's own arithmetic, no behaviour choice), or a fresh implementer is given only the corpus and the statement "digits are produced by repeated rounding in double arithmetic" and must find a rule that passes all 6,531 strings. Player-visible only in number text in the Lua UI (rare), so last |
| - | `gameplay.cooking.evolved.001`, `gameplay.fixing.repair.001`, `gameplay.muscle.strain.001` | none (status `unspecified`, no code) | the three rows | none | `spec/sim/crafting.md` E0 to E9 exists for the first; none for the others | Nothing to replace. When they are built, build them on Track C from the specs; the owner's 2026-11-03 note called them "Track P candidates" but no session took the offer |

### Items that look ported but are not

- `lua.vm.math.results.001` (fdlibm math functions, patch 0045): public C source of fdlibm from netlib under the permission notice kept in
  the file, `ORIGIN clean`; 18 of 1,147 rows still differ in the last digit from the game's own JRE routines (GPL, not read). Not on the list.
- `crates/plugins/runtime/lua_ports/` (`pz-lua-ports`): the Track P crate for shipped-Lua ports, empty. Nothing in it.
- The ECS port of the owner's own engine (2026-11-07, steps PW/PI, "Track P for the plugin structure which follows the owner's engine"): the
  reference is the owner's Apache-2.0 engine, not the game; `REFERENCE.md` files in the packages say so. Not a clean-room item.
- `crates/PORTED.md` is a frozen record of the cutover of 2026-11-07 (where the old tests went), not an inventory.
- 50 ledger rows `clean (class E read ...)` and the many `class E read: yes` entries: the normal two-sided method (a spec writer reads,
  an implementer of another session builds from the spec). Not Track P. Their risk is in "Looks like a clean-room problem" below.

## Replacement steps (each item)

1. **Spec review by a fresh spec writer.** The spec text of items 1 to 5 was written or corrected by the Track P implementer while the
   code was in view. A spec writer (class E allowed) reads each rule for structure: remove anything code-shaped (order of calls, internal
   splits), keep behaviour, inputs, outputs and numbers. A rule with only a source origin gets a stock scene first (item 5: reach,
   tree on the player's square, loaded-area edge; item 4: the room light's spill; item 2: LD18, the upper vertex colours).
2. **Oracle numbers.** Capture the missing scenes under the client lock (silenced, scratch profile, `-nosound`), record run ids in the
   ledger row, and fix the hold-out set apart (the `fitted:` rule of `docs/dev/conventions.md`).
3. **A fresh implementer from the spec only.** A session that has not read `../pzr-reference/`, `docs/references/PZ_Optimization/src/`
   or the shipped Lua's behaviour, and that did not write the ported module. It states "class E read: no" and the files it used in the
   roadmap entry and PROVENANCE.
4. **Delete the ported module and its trace**: the `ported/` folder or the files listed above, the `Track P` header comments, the
   `ported` mentions in `mod.rs` re-exports, the shader if replaced. No tombstone (`docs/dev/conventions.md`).
5. **Run the harness.** `tools/parity/render_scene/lit_metrics.py` (floor, wall, object and edge regions, noise floors 0.18/0.18/0.16,
   0.16/0.14/0.08, 2.3/2.1/1.7), `upper_level_objects.py`, `tools/oracle/screens.py` sidecars for the switch listing, the `render_scene`
   FAIL lines must not grow (55 distinct at the end of round 4), `light_bench` stays within its limits (recompute 0.78 ms standing,
   frame work 6.15 ms at 15 lightFPS), `python3 tools/check_tags.py`, `python3 tools/spec_names.py --check`.
6. **Ledger and PROVENANCE**: row `origin` becomes `clean`, `status` stays or moves per the harness, the PROVENANCE entry of the
   rewrite names "class E read: no" for the implementer and keeps the spec writer's read as the spec's provenance.
7. When items 1 to 6 are done and 7 is decided, update the release gate checklist in `docs/clean-room.md` ("Before anything goes
   public", step 3) with the date.

Suggested session split (three agents at most): A, spec writer for items 1 to 4 (review and the two missing measurements); B, harness
author for the item 5 scenes; C, implementer for items 1 to 3 after A. Items 4 and 5 follow their measurements; item 6 is a ledger and
spec pass with at most small code changes.

## Sessions that did Track C work after seeing source

Entries are ordered by how much they should worry the owner. "Touched" is what the roadmap and PROVENANCE say, not a code diff.

| Date | Task | What was seen | Code touched | Recommended action |
|---|---|---|---|---|
| 2026-11-08 | Motion oracle phase 1 (harness author, tooling only; self-described "Track P read of the decompiled input and animation code for hook points") | The game's input and animation code, for hook points; paths said to be in `.local/class-e-reads/` but no file of that date is there (nearest: the twist-reparent list of 2026-11-09) | The same entry built our side of the scripted run: `crates/apps/client/src/logic/input_script.rs`, `play/script_run.rs`, `play/script_window.rs`, `position_log.rs` (key script applied per update, per-update log of tracks and variables) | The scripted input is test tooling, "no engine behaviour changed" per the entry, but it is code in `crates/` written after a class E read. Owner to decide: accept as tooling, or have a fresh implementer re-write the script reader and per-update log from `docs/dev/tool-formats.md` and `tools/parity/player_motion/scripts.py`. Record the missing paths file |
| 2026-11-11 | Lighting rounds 2, 3, 4 (implementer; Track C until a mid-session owner decision in round 2, then Track P) | Rounds 2 to 4: see items 1 to 5; round 2 also read the install's polygon shaders as data | Items 1 to 5. Round 2's "Track C" part (stock seen flags for the offscreen renderer `--stock-seen`, the per-region metric, the noise floor) came before the read in the same session | The Track C part before the owner's decision is clean if the log order holds; the session then also wrote code for behaviours it had read about. Treat all lighting code written by those three sessions as ported (it is, by their own marking) and replace per the table |
| 2026-11-11 | Tasks K-1 and K-2, the look-in and the roof room (implementer, Track C) | A grep for a sprite name over the reference folders printed two lines of a decompiled class of the PZ_Optimization overrides (a call that adds a floor sprite). Recorded in PROVENANCE ("Accident to record") | `renderer/shared/src/logic/world/cutaway/peek.rs`, `world/peek_edges.rs`, the roof room, `LevelPlan` (levels -1 to 4 and the underground rule), K-4 test tooling | The two lines concern the roof floors rule (C31), which K-6 built in a fresh session (`plugins/simulation/world/src/logic/roof_floors/`, "a fresh session", class E not read). K-1 and K-2 do not touch that rule: low risk. Keep the PROVENANCE note; no code action |
| 2026-11-11 | Credits screen of `pz-client` (the menu) (implementer, Track C) | One grep of the shipped credits screen Lua with six lines of context, naming the enum constant the screen compares roles with | `plugins/runtime/lua_classes/src/versions/b42_22_0_e013dbb529/zombie/core/` (credits role group, role, name classes), `support/client/credits_book.rs`, `credits_constants.rs`; `pz-ui` size-change marks; VM patch 0048 | Low: the read gave an identifier the Lua already uses (class D territory). Not recorded in `spec/PROVENANCE.md` (only in the roadmap log): add a line. No code action |
| 2026-11-11 | Interface step U4, input and focus (implementer, Track C) | One line of the shipped default key list, to find which engine name it calls, answer: the left mouse button constant is 10000 | `pz-ui` `logic/input/` (150 tests), key binding file reading | Low: one constant, also measurable from the stock's saved key file (which the entry lists as an oracle output). Not in PROVENANCE: add a line. No code action |
| 2026-11-11 | Audio, interface sounds (spec writer, class E read: yes) | The sound manager, the main-menu, options and credits screens' Lua behaviour, and an `objdump`/`nm`/`strings` inspection of two functions in the video library's native binaries, "flagged for the owner's review against the licence's ban on decompiling" | None by this session (spec only); the audio implementer of the same day worked from the spec and the traces | Owner to read the flag in PROVENANCE (`spec/audio/ui.md`) and `docs/legal-notes.md`; if the owner rules the inspection out, strike the two facts that came from it (the video library registers a 48 kHz stereo sound system; no sound-off flag set by the game) and re-measure with the OpenAL stand-in, which the entry says already confirmed them |
| 2026-11-05 | Farming and animals spec (spec writer, class E not read) | Parts of three shipped farming Lua files, a few lines of growth and health functions displayed while looking for call shapes; constants seen by accident were removed or measured | None (spec); no farming code yet | The entry itself says a session that has not seen the Lua can re-measure the tables. Do so before a farming implementer starts |
| 2026-11-05 | Crafting spec (spec writer, oracle first) | The shipped crafting timed action's order of calls and one constructor shape (class A, behaviour) | None (spec) | Low; entry recorded |
| 2026-11-05 | Lua VM error texts (spec writer) | "A handful of lines" of the Lua VM Java source, for the running closure's name in call errors | None by the spec writer; patches 0024, 0025 from the spec, oracle-confirmed on all 208 cases | Low; the entry is recorded; patches say `ORIGIN clean`. Fine |
| 2026-11-07 | Plugin structure steps PW and PI (implementer, "Track P" in the log) | The owner's own engine, read-only (not the game) | `plugins/core/input`, `window`, skeleton | Not a clean-room matter; the label "Track P" is misleading and could be reworded in the log by the owner |

## Looks like a clean-room problem

Listed so the owner can decide; none is a confirmed breach.

1. **Ported code outside the `ported/` folders.** The Track P rule is "own module or crate, behind an interface the clean code uses". The
   lighting rounds put only `corner_piece_light.rs` and the polygon casting under `ported/`. The rest of what rounds 3 and 4 wrote after
   reading source is in ordinary files: `wall_light.rs`, `sprite_light.rs` (`lit_as_named`, `Ambient`), `sprite_light.wesl`, `source.rs`,
   `source_field.rs`, `lamp_sources.rs`, `level_facts.rs`, `lamps.rs`, `light_lamps.rs`, `lamp_field_cache.rs`, `vision_polygon_pass.rs`,
   `vision_polygon.wesl`, `cast_vision_shadow.rs`, `read_shadow_casters.rs`, `vision_casters.rs`, `scene_thread.rs` polygon casts. A release
   audit that greps for `ported` finds 7 files; the real surface is about 15. Action: an implementer moves them under `ported/` folders
   (no behaviour change) or the registry says plainly which files are ported (this file does, as a start). Add a `Track P` header line to
   each.
2. **`spec/PROVENANCE.md` names a shader path that no longer exists**: `renderer/vanilla/src/shaders/tile/vision_shadow.wesl`; the file
   is `shaders/vision_polygon.wesl`. A release audit would not find it. Fix the entry.
3. **Two accidents are only in the roadmap log, not in PROVENANCE**: the credits grep and the U4 line of the key list (table above).
4. **The scripted-input client code after a class E read** (2026-11-08, first row of the session table).
5. **Source-only rules that fed code.** 596 ledger rows are `source-only` (specified from class E, no oracle); by status none is
   implemented, but the notes of 127 `implemented` or `verified` rows carry "source only" for part of the rule, and some `source-only`
   rows have code (`render.lighting.draw.001`, `.002`, `.004`: floor interpolation, wall nudge, items; round 4 confirmed the nudge by
   stock pictures, so the status is stale; the other two are still source only). `docs/clean-room.md` says a class-E-only constant must
   be reproduced by an oracle before use. Action: a spec writer or auditor walks the 127 rows (list: `awk -F'\t' 'NR>1 && ($5=="implemented"||$5=="verified") && $9 ~ /source[- ]only/' spec/ledger/*.tsv`) and, for each, either finds the oracle run that confirmed
   it since or marks the code `fitted:`/`source:` in the next implementer pass. I did not do this walk; the 12 `implemented` rows are in
   the table of `docs/parity/fitted-constants.md` only where a constant is involved.
6. **Specs written by the Track P implementer, in the code's shape.** LD2, LD17, LS-S6 "As built" and VD7's addendum were written by the
   same session that wrote the code. Step 1 of the replacement steps (review for structure) applies to them first; they are the likeliest
   to describe the original's structure.
7. **Round 2's Track C to Track P switch inside one session**: the log order says the Track C work came first, but no commit separates
   the two; the owner has only the log's word.
8. **The audio objdump flag** (session table).
9. **Class E read by auditors whose only deliverable was code-adjacent**: the 2026-11-11 audits (cut-away, cone face, window pacing, pole top) wrote reference models in Python under `tests/oracle/` after class E reads (`peek_model.py`, `roof_floor_model.py`, `check_cutaway.py` rules). Python models of a rule written by someone who read the rule are translations in effect; the implementers of K-1, K-2, K-5 and K-6 used those models as input. This is the normal method (the spec writer's models are spec), but if a release audit counts `tests/oracle/render/roof_floor_model.py` as code derived from source, it is. Not Track P-marked. Owner to say whether these models need the `ported` mark.

## Could not determine

- Which of the 127 `implemented`/`verified` rows with "source only" in the notes have code that depends on the source-only part.
- Whether the Track C part of lighting round 2 was in fact done before the source was read (the log says so; there is no timestamp).
- The paths file of the 2026-11-08 motion-oracle harness author (no `.local/class-e-reads/` file carries that date or topic).
- Whether any other implementer saw source and did not record it: the roadmap says "not opened" for every other implementer entry; a similarity run (`tools/similarity_check`) against the corpora was not run here (read-only audit, no tools run).
- What the clothing case in the owner's list refers to: the roadmap and PROVENANCE contain no clothing accident; the clothing implementers record "class E not read; the shipped body-location Lua was run, not read" and the make-up spec writer's class E read (2026-11-11) was followed by an implementer of a different session. If a different clothing event is meant, it is not in the logs I could grep.
- Whether `tests/oracle/lua_vm/numfmt_model.py` should count as ported code (a translation of the arithmetic into Python by the spec writer who read the routine). It sits outside `crates/` and is the spec's reference model.
- The exact list of files that round 2 of the lighting work changed beyond the `ported/` folder (the roadmap gives areas, not a file list).
