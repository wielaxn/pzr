# Spike 2.7: per-tick Lua cost, patched Lua 5.1 against LuaJIT

Role: harness author / implementer (Track C, measurement). Date: 2026-11-03. Roadmap step 2.7 in
[roadmap](../roadmap.md). Follows [lua-vm-approach](lua-vm-approach.md) (spike 2.6), which left "per-tick Lua cost"
unmeasured for every VM.

Question (owner request): most of the real Lua cost is per tick, not load time. Is a LuaJIT variant worth carrying
next to the patched stock Lua 5.1.5 base?

Scope rule, as in 2.6: "patch" means a patch to the interpreter's C source. The game's Lua and the Workshop mods are
never edited; they were read as data (counts and paths only, no text is quoted here). The game was not started.

> **Superseded (2026-11-03).** The recommendation in this spike (section "Short answer" item 5 and the verdict in
> section 8) was written before spike 2.8 and is no longer the plan. Owner decision: use the patched LuaJIT with the
> JIT on as the Lua VM ([luajit-patches](luajit-patches.md), [architecture](../../design/architecture.md)). The
> measurements below stand; the patched Lua 5.1.5 stays as the fallback only.

## Short answer

1. **LuaJIT is faster, by a factor that depends on the kind of Lua**: on the Lua UI toolkit it is 1.4x to 2.4x faster
   with the JIT on (C/B 0.41 to 0.72 of the patched-5.1 time) and 1.1x to 1.5x with the JIT off (D/B 0.69 to 0.89,
   the hand-written assembly interpreter alone). Pure Lua code gains 4x (JIT) and 2x (interpreter). A loop made only
   of bridge (userdata) calls gains 16% with the JIT and nothing without it.
2. **The patches cost nothing measurable in time**: patched 5.1 (B) against stock 5.1 (A) is 0.95 to 1.06 on every
   workload (inside the run-to-run spread). They do cost memory: +32% Lua allocation per tick.
3. **Bridge calls do not stop the JIT in the sense of aborting traces.** LuaJIT ends a trace before a call to an
   ordinary C function (every `mlua` host function is one) and starts a new one after it ("stitching"). In 12
   workloads (2,547 traces started, 264 aborts), **no abort was caused by a host call**; the host calls show
   up as 5 to 455 stitched traces per workload. The calls themselves cost the same on every VM (32 to 38 ns each in
   this build).
4. **Whole-frame effect is small today and moderate later.** Using the PZ_Optimization measurements of Lua's share of
   the original's frame (7% of the game thread on a drive route, 4% to 17% for UI scenes), the JIT would save about 2%
   to 6% of a frame at today's balance, and about 5% to 15% of the new frame (8% on the drive route) if the rest of the
   frame becomes three times faster; the interpreter alone (JIT off) saves about half of that.
5. **Recommendation: do not carry a LuaJIT variant now.** Keep the patched Lua 5.1.5 as the only shipped VM. The gain
   is real but is a few percent of a frame; the cost is a second VM whose table order and `%` cannot match the game
   without invasive changes to the assembly interpreter and the trace recorder (section 7), and without those it fails
   parity in ways a player sees (menus built in `pairs` order, one foraging data table). Revisit if step 2.8 delivers
   a LuaJIT build that passes the probe battery and the table-order model check, and a Rust-engine frame shows Lua
   above about 15% of the game thread (the trigger numbers are in section 8).

## 1. What was built

All code is in `spikes/lua-load/` (standalone; nothing under `crates/`, `xtask/` or the root `Cargo.toml` changed).

| Path | What |
|---|---|
| `src/pertick.rs` | The benchmark mode (`--pertick <workload>`): fake engine host side, event firing, timing, JSON result line. One process runs one workload on one VM. |
| `src/fakeworld.lua.in` | The fake engine: class specs (players, zombies, squares, containers, items, UI elements, textures, fonts, core options), the `Events` registry, static namespaces, engine global functions. Runs before the shipped Lua loads, so these are real objects, not stubs. |
| `src/workloads.lua.in` | The workloads, the handler pruning and the report. |
| `src/jittrace.lua.in` | `jit.attach` recorder for trace starts, completions, aborts and link types (LuaJIT only). |
| `src/prelude.lua.in` | Changed: after loading, `__pzr_lean()` swaps the bookkeeping stubs for cheap ones that only count their uses. |
| `analysis/pertick_driver.py` | Runs every (workload, variant, repeat) in its own process, interleaved, pinned to the idlest core, waits for no game server, records the load average; `summary` prints the tables. |

Engine objects are `mlua` userdata, one Rust type per fake class (a const-generic `Obj<C>`), each with its own
method table that is an ordinary Lua table (the hookable shape from 2.6). Methods are plain host functions made from
data: getters, setters, constants and no-op draw calls with ten ignored arguments. Lists are a `JList` userdata
(`size`, `get`, `add`, `contains`, ...). Unknown methods are listed in the report and answered by a guess
(`is*`/`has*` false, `set*` nothing, number-like getters 0, others nil).

The fake world (configurable): `--zombies` (1,000 used), `--players` (1), `--items` (60 in the player inventory), 64
squares, textures and fonts. The shipped Lua is loaded as in 2.2 (1,395 files, load order measured in 2.5), after the
game's `stdlib.lua` and the surface shim.

### Variants

| Name | VM | Table-order patch | `%`, number text, suffix patches | Lua-level setup |
|---|---|---|---|---|
| A | stock Lua 5.1.5 (`mlua` `lua51`) | no | no | `stdlib.lua` + surface shim |
| A0 | stock Lua 5.1.5 | no | no | nothing (only the two micro workloads can run) |
| B | Lua 5.1.5 + patches 0001 to 0004 | yes | yes | `stdlib.lua` + surface shim |
| C | LuaJIT 2.1 (`mlua` `luajit`, vendored `luajit-src` 210.7.4), JIT on | **no** | **no** | `stdlib.lua` + surface shim |
| D | same build, `jit.off()` called once at start | **no** | **no** | `stdlib.lua` + surface shim |

**C and D lack all four patches**, not only the table-order one: they have hash-order `pairs`, C `%` and `%.14g`
number text, and two shipped files do not load (the numeric-suffix file and the unknown-escape file; `files_syntax`
is 1 on A, 0 on B, 3 in C and D with the mod set because one mod file also fails there). So C and D do very slightly
less work than a patched LuaJIT would; section 7 discusses what that could add. A fixed `string.sort` stand-in (a
Java-side string member the 2.6 shim lacked; the inventory sort calls it) was added to the fake world for all
variants. The load-time instruction hook of the earlier spikes is removed before timing, because LuaJIT does not
compile while a hook is set.

Build commands:

    cd spikes/lua-load
    CARGO_TARGET_DIR=../../.local/spikes/lua-load/target-stock cargo build --release -j 4 --features lua51
    patches/build-variant.sh all 0001-ordered-tables.patch 0002-number-text.patch 0003-java-modulo.patch 0004-number-suffix.patch
    CARGO_TARGET_DIR=../../.local/spikes/lua-load/target-luajit cargo build --release -j 4 --features luajit
    python3 -I analysis/pertick_driver.py run --out out.jsonl --reps 7 --workloads ui_inventory,events_tick --ticks 2000 --warmup 800
    python3 -I analysis/pertick_driver.py summary out.jsonl

## 2. Workloads

A tick is one call from Rust into the Lua side (or, for events, the Rust loop that calls every handler), timed with
`Instant`. Each run: warm-up ticks (800 to 5,000, so the JIT has compiled), then 600 to 20,000 timed ticks, then 200
ticks with the collector stopped to read allocation per tick.

| Workload | One tick is | Notes |
|---|---|---|
| `events_tick` (a) | `OnTick`, `OnRenderTick`, `OnPreUIDraw`, `OnPostUIDraw` once; `OnPlayerUpdate` per player; `OnZombieUpdate` per zombie (1,000) | Shipped Lua only. |
| `events_periodic` (a) | `EveryOneMinute`, `EveryTenMinutes`, `EveryHours`, `EveryDays`, `OnPlayerMove`, `OnContainerUpdate`, `OnClothingUpdated` once each | Cost of one full set of fires (the real rates are minutes apart). |
| `events_mods` (d) | `events_tick` with 10 Workshop items loaded on top | KillCount, ThisIsYourLife, a bath-and-shower mod, a horde-events mod, EquipmentUI, Inventory Tetris, Skyblock, a zombie-behaviour mod, a traits overhaul, a seasons mod. 1,995 Lua files in all. |
| `ui_hud` (b) | one UI frame: render the equipped-item panel and the hotbar (13 elements); update every 6th frame | The 10 Hz element update at 60 fps from the PZ_Optimization notes. |
| `ui_context` (b) | one frame of an open context menu with 24 options and a sub-menu of 8 (2 elements) | |
| `ui_inventory` (b) | one frame of the shipped inventory page over a 60-item inventory (20 elements) | Created by the shipped constructors. |
| `ui_crafting_list` (b) | one frame of the toolkit's scrolling list with 200 recipe-style rows (1,280 draw calls a frame) | Not the crafting window itself, see limits. |
| `ui_combined` (b) | all of the above except the crafting list: two inventory pages, the HUD pieces, an open menu with a sub-menu, a 100-row list (57 elements) | A busy frame. |
| `timed_update` (c) | three inventory-transfer actions validated and updated, plus the queue's tick handler | |
| `timed_lifecycle` (c) | create one transfer action, validate it, update it five times | Completion (`perform`) needs sound and animation engine calls and is not run. |
| `micro_pure` (e) | table building, string format and `gmatch`, closures, metatable method calls, string-keyed tables | The JIT's best case. About 500 table and string operations. |
| `micro_bridge` (e) | 3,000 userdata getters and 200 setters in tight loops | The JIT's worst case. |

The UI frame is driven by a small Lua stand-in for the engine's UI manager (render: prerender, render, then children
in order; update every 6th frame). Layout, clipping and the draw-command buffer are engine-side and not modelled.

## 3. Results, quiet pass (the main pass)

Condition: no game server or game client running (the driver waits for none and logs it; 0 of 350 runs had one);
each run pinned to the idlest core (median idle 100%, minimum 72%); `vmstat` during the pass: about 81% CPU idle and 15%
IO wait. The load average stayed between 7.0 and 9.7 (median 7.4) the whole time, but it is blocked IO of the desktop
(a 32-thread machine), not CPU load, so the pass is **quiet in CPU terms and "loaded" by the load-average number**.
Other things running: a browser, a music player, an editor, a video player (all near idle); the other agents'
builds ran at nice 19 and did not overlap timing. CPU: AMD Ryzen 9 9950X3D. 7 repeats per cell, interleaved with the
variant order rotated each repeat, one process per run. Medians of the 7 per-repeat medians in microseconds per tick,
with the min to max of the 7 in brackets; `events_mods` is from its own pass (`mods_*.jsonl`, same conditions, load
average 6.7 to 6.9).

| Workload | A stock | B patched | C JIT on | D JIT off |
|---|---|---|---|---|
| `events_tick` | 2.67 (2.60-2.73) | 2.76 (2.71-2.81) | 2.00 (1.99-2.01) | 2.23 (2.17-2.35) |
| `events_periodic` | 3.92 (3.88-4.03) | 4.09 (4.02-4.24) | 2.47 (2.43-2.50) | 3.00 (2.96-3.03) |
| `events_mods` | 683 (671-704) | 665 (649-671) | 411 (400-430) | 550 (532-590) |
| `timed_update` | 1.15 (1.12-1.20) | 1.14 (1.11-1.18) | 0.75 (0.74-0.80) | 0.91 (0.89-0.97) |
| `timed_lifecycle` | 6.26 (6.04-6.59) | 6.63 (6.50-6.90) | 5.18 (5.03-5.45) | 5.43 (5.38-5.62) |
| `ui_hud` | 18.4 (18.3-19.5) | 19.1 (18.8-20.1) | 10.8 (10.6-10.9) | 15.3 (14.6-16.1) |
| `ui_context` | 21.9 (21.2-22.0) | 22.0 (21.8-22.8) | 12.7 (12.3-13.9) | 18.0 (17.5-18.6) |
| `ui_inventory` | 242 (238-253) | 239 (236-251) | 97.9 (96.3-105) | 164 (162-170) |
| `ui_crafting_list` | 301 (282-314) | 296 (289-311) | 213 (209-234) | 263 (254-269) |
| `ui_combined` | 580 (576-601) | 589 (582-597) | 270 (261-276) | 431 (413-434) |
| `micro_pure` | 58.2 (57.3-60.5) | 55.3 (55.1-56.3) | 13.5 (13.0-21.7) | 26.6 (26.4-27.6) |
| `micro_bridge` | 124 (122-183) | 123 (122-127) | 102.5 (99.1-106) | 122 (116-157) |

Ratios of the medians (below 1 means faster than the denominator):

| Workload | B/A (patch cost) | C/B (JIT on) | D/B (JIT off) | C/D (what the JIT adds) |
|---|---|---|---|---|
| `events_tick` | 1.03 | 0.73 | 0.81 | 0.90 |
| `events_periodic` | 1.04 | 0.61 | 0.73 | 0.83 |
| `events_mods` | 0.97 | 0.62 | 0.83 | 0.75 |
| `timed_update` | 0.99 | 0.66 | 0.80 | 0.82 |
| `timed_lifecycle` | 1.06 | 0.78 | 0.82 | 0.95 |
| `ui_hud` | 1.03 | 0.56 | 0.80 | 0.70 |
| `ui_context` | 1.01 | 0.58 | 0.82 | 0.71 |
| `ui_inventory` | 0.98 | 0.41 | 0.69 | 0.60 |
| `ui_crafting_list` | 0.98 | 0.72 | 0.89 | 0.81 |
| `ui_combined` | 1.01 | 0.46 | 0.73 | 0.63 |
| `micro_pure` | 0.95 (A0/A 0.91) | 0.24 | 0.48 | 0.51 |
| `micro_bridge` | 0.99 (A0/A 1.00) | 0.84 | 0.99 | 0.84 |

Using the minimum of the 7 repeats instead of the median changes no ratio by more than 0.03.

### Tail latency (p99 per tick, median over repeats, microseconds)

| Workload | A | B | C | D |
|---|---|---|---|---|
| `events_tick` | 2.79 | 2.89 | 2.13 | 2.38 |
| `events_mods` | 714 | 677 | 434 | 570 |
| `ui_hud` | 23.0 | 23.9 | 12.8 | 18.7 |
| `ui_inventory` | 639 | 722 | 321 | 383 |
| `ui_combined` | 1,407 | 1,684 | 722 | 895 |
| `micro_pure` | 551 | 784 | 175 | 307 |
| `micro_bridge` | 129 | 127 | 106 | 132 |

For the UI workloads the p99 is the frame on which the 10 Hz update also runs (about 2.5x the median frame), plus
collector steps. The JIT and the interpreter of LuaJIT both lower the tail; on the pure-Lua mix the tail is the
collector (A 551 us, B 784 us, C 175 us), and B's longer tail follows from its 32% larger heap.

### Allocation per tick (bytes allocated by Lua, collector stopped)

| Workload | A | B | C and D |
|---|---|---|---|
| `ui_inventory` | 32,714 | 43,416 (+33%) | 23,021 (-30%) |
| `ui_combined` | 65,706 | 87,208 (+33%) | 46,261 (-30%) |
| `micro_pure` | 81,907 | 108,627 (+33%) | 36,847 (C), 59,137 (D) |
| `events_mods` | 1,350 | 1,672 (+24%) | 1,118 / 1,129 |
| `ui_hud`, `events_tick`, `timed_update` | 0 to 5 | 0 to 6 | 0 |

### Which handlers exist, and what they cost (profile pass, B and C)

Shipped Lua registered at load: `OnTick` 4 handlers that survive (the timed-action queue, a debug context-menu check,
the digging helper and the vehicle-dashboard damage check; 21 `OnTick` registrations exist in the files but most are
inside functions or in tests and debug tools that do not run at load), `OnPostUIDraw` 1, `OnPlayerMove` 1,
`OnClothingUpdated` 2, `OnContainerUpdate` 1, `EveryTenMinutes` 1 that ran (xp; the farming, campfire and rain-barrel
ones are registered by global-object-system files that do not finish loading in the stub world), `EveryHours` 1, `EveryDays` 1. **None for
`OnZombieUpdate` or `OnPlayerUpdate`** (3 `OnPlayerUpdate` registrations are tutorial and debug code inside functions),
so with the shipped Lua alone the per-zombie loop costs only the engine's calling loop.

| Event | Handler (file:line) | B us/call | C us/call |
|---|---|---|---|
| `OnTick` | `client/Mining/DiggingUtil.lua:5` | 0.89 | 0.76 |
| `OnTick` | `client/Vehicles/ISUI/ISVehicleDashboard.lua:659` | 0.42 | 0.28 |
| `OnTick` | `client/TimedActions/ISTimedActionQueue.lua:279` | 0.26 | 0.18 |
| `OnTick` | `client/DebugUIs/DebugContextMenu.lua:1392` | 0.10 | 0.06 |
| `OnPostUIDraw` | `client/Tutorial/TutorialSetup.lua:15` | 0.29 | 0.05 |
| `EveryTenMinutes` | `server/XpSystem/XpUpdate.lua:293` | 0.87 | 0.40 |
| `OnPlayerMove` | `server/XpSystem/XpUpdate.lua:9` | 0.58 | 0.24 |
| `EveryDays` | `shared/Fishing/FishingUtils.lua:276` | 0.33 | 0.07 |
| `EveryHours` | `server/radio/ISDynamicRadio.lua:138` | 0.29 | 0.11 |

The whole shipped per-tick event cost is 2.7 us (B). The 10-mod case has 78 surviving handlers (57 `OnTick`, 18
`OnPlayerUpdate`, 2 `OnZombieUpdate`, 2 `OnPostUIDraw`, 1 `OnPreUIDraw`); per tick the 2 per-zombie handlers (both from
the zombie-behaviour mod, 0.31 us a call on B, 0.22 on C) cost 613 us of the 658 us (B) because they run 1,000 times
each; the heaviest per-call handler is Inventory Tetris's equipped-item validation (25 us on B, 23 us on C, run once
per player per tick). So **mod per-zombie handlers, not the shipped Lua, set the per-tick event cost**, and their cost
is dominated by the call boundary (about 0.2 to 0.3 us per call, from the Rust `mlua` call itself) that LuaJIT does
not reduce much.

9 mod handlers errored on their first calls in the fake world (they need engine objects the fake world lacks) and
were removed before timing (listed in the result files as "pruned"). Two other mods were tried and left out: one hung
at load on engine calls the fake world does not answer (killed by the setup watchdog), one printed so much that its
result line was lost. A mod that the fake world drives mostly into stubs (ChaosMod: its config tables came back as
stubs, 7,000 stub reads a tick) was dropped; the final set averages 50 stub reads a tick.

## 4. Results, loaded pass

16 busy-loop processes at nice 19 spread over the machine while the benchmark ran (so the shared cache, memory
bandwidth and SMT siblings were contended, but not the benchmark's own core when the scheduler kept it there), load
average 8 to 23 (median 20). Subset of workloads, 7 repeats, same interleaving.

| Workload | A | B | C | D | C/B | D/B |
|---|---|---|---|---|---|---|
| `events_tick` | 2.75 | 4.10 | 2.04 | 3.30 | 0.50 | 0.80 |
| `ui_hud` | 23.7 | 20.6 | 14.8 | 20.6 | 0.72 | 1.00 |
| `ui_inventory` | 262 | 348 | 135 | 174 | 0.39 | 0.50 |
| `ui_combined` | 761 | 682 | 302 | 452 | 0.44 | 0.66 |
| `micro_pure` | 58.5 | 57.1 | 14.2 | 42.8 | 0.25 | 0.75 |
| `micro_bridge` | 181 | 132 | 150 | 170 | 1.13 | 1.29 |
| `events_mods` | 1,055 | 687 | 447 | 554 | 0.65 | 0.81 |

Spread under load is large (a cell's min and max differ by up to 1.5x; B/A ranges 0.65 to 1.49, which is noise, since
A and B are the same interpreter speed), so only the large ratios mean anything: C/B between 0.25 and 0.72 holds, and
the JIT-on gain on UI and pure Lua is unchanged or slightly larger under load. The bridge-only loop (`micro_bridge`)
is the exception: its C/B moved from 0.84 to 1.13, i.e. under contention its small JIT gain disappears into noise.
Do not compare the two passes' absolute numbers.

## 5. JIT behaviour (variant C, `jit.attach` recorder)

One run per workload after 1,500 warm-up and 3,000 timed ticks (300 and 600 for `events_mods`); counts cover the whole
run including warm-up. "Stitch" is a trace that ended at a call to a C function and was linked to a new trace that
starts after the call; every host function from `mlua` is such a call. An "abort" is a recording that gave up.

| Workload | Traces started | Completed | Aborted | Stitched links | Aborts at a call bytecode |
|---|---|---|---|---|---|
| `micro_pure` | 62 | 44 | 18 | 5 | 0 |
| `micro_bridge` | 22 | 22 | 0 | 5 | 0 |
| `events_tick` | 51 | 50 | 1 | 21 | 0 |
| `events_periodic` | 65 | 63 | 2 | 26 | 0 |
| `timed_update` | 39 | 39 | 0 | 16 | 0 |
| `timed_lifecycle` | 71 | 70 | 1 | 44 | 0 |
| `ui_hud` | 247 | 234 | 13 | 174 | 0 |
| `ui_context` | 101 | 96 | 5 | 62 | 0 |
| `ui_crafting_list` | 161 | 158 | 3 | 110 | 0 |
| `ui_inventory` | 542 | 471 | 71 | 254 | 2 |
| `ui_combined` | 825 | 752 | 73 | 455 | 10 |
| `events_mods` | 361 | 284 | 77 | 117 | 0 |

Abort reasons (all workloads together, most common first): "leaving loop in root trace" and "inner loop in root trace"
(a nested loop, typical of `pairs` and `ipairs` over child lists), "loop unroll limit reached" (20 in
`ui_inventory`), "down-recursion, restarting" (the recursive render walk), "NYI: bytecode FNEW" (creating a closure
inside a hot loop) and "NYI: bytecode UCLO" (closing an upvalue; 31 in `events_mods`), "NYI: return to lower frame"
(10 in `events_mods`), "persistent type instability" (4 in `ui_combined`), "NYI: mixed sparse/dense table" (1 to 2).
The 12 aborts that the recorder attributes to a call-type bytecode are all "leaving loop in root trace" on `ITERC` (an
iterator call, `pairs`/`ipairs`), not on a host function.

Reading it:

- **Bridge calls do not stop the JIT.** No abort reason names a C function, a userdata or a bad argument type. Each
  host call splits a trace in two (the stitched links: 5 in the 3,200-call bridge loop because the loop body is
  recorded once and re-entered, 21 to 455 in real workloads). A stitch is cheap, but it ends optimisation across the
  call: values in registers are written back, type guards are repeated on the other side, and the host function is
  never inlined.
- The JIT still wins when calls are frequent. In `micro_bridge` it is 16% faster than the interpreters although every
  third operation is a host call; the benefit is the loop and arithmetic around the call. The call itself costs the
  same: 38 ns on A, A0, B and D, 32 ns on C (a getter plus loop overhead, measured with 3,200 calls a tick).
- The `ui_*` workloads issue 24 to 1,280 no-op draw calls a frame (212 in `ui_inventory`, 579 in `ui_combined`,
  1,280 in the crafting list) at about 35 ns each: 7 to 20 us of a 100 to 590 us frame. So in this fake world the
  bridge is 3% to 8% of UI time and the rest is Lua work between calls, which is what the JIT speeds up. The real
  bridge does more per call (overload resolution, argument conversion, list conversion), so its share would be
  larger; at the 31 to 40 ns measured in 2.6 a call costs about the same as one of these, and any real-bridge cost
  above that does not benefit from LuaJIT at all.
- JIT warm-up was not measured separately (warm-up ticks are excluded from the timings). Interpreted and compiled
  code share the run until traces form; with 800 warm-up frames the UI workloads were fully compiled.

## 6. Whole-frame estimate

What share of a real frame is Lua? Measurements from PZ_Optimization, taken on the original's own interpreter (Kahlua),
read only for these numbers (`docs/findings-ui-snappy-2026-09-30.md`, `findings-ui-latency-2026-10-14.md`,
`findings-gt-offload-2026-09-27.md`, `findings-louisville-120-2026-10-05.md`):

- Lua UI (update plus render) as a share of the frame, stock, bench save standing still, 240 fps cap (a 4.2 ms
  frame): HUD 2.7% to 4.0%, inventory open 8.1% to 9.8%, crafting window 16.6%, world map 39.6% (mostly map drawing).
  The open character panel adds about 0.55 ms of Lua UI a frame.
- Lua as a share of the game thread on a drive route (a 120 km/h flip drive, game step p50 13 ms): 7.4% of wall
  samples, about 1 ms.
- Kahlua's UI time is 54% interpreter (call frames, table lookups), 16% reflective Java calls, 11% number boxing.
- With about 2,000 zombies the game thread is 98% busy at 23.7 fps; the mod-compat notes counted 132,000 to 143,000
  worker-fired `OnZombieUpdate` events in a run of two NPC mods.

Our UI frames (240 us for the inventory page, 590 us for the busy frame, 19 us for the HUD pieces) agree in size with
their numbers (279 us a frame for the inventory pages, about 0.2 to 0.4 ms of a 4.2 ms frame), which is the only
cross-check available, since the fake world is not their scene.

Estimate, saving as a fraction of the original frame = Lua share f times (1 - r), r from the tables above (C/B or D/B,
assuming our patched 5.1 is about as fast as Kahlua, which was not measured):

| Scene | f | JIT on (r = C/B) | JIT off (r = D/B) | Frame saved, JIT on | Frame saved, JIT off |
|---|---|---|---|---|---|
| Drive route, all Lua | 7.4% | 0.6 (events 0.6 to 0.7, UI 0.4 to 0.7) | 0.8 | 3.0% | 1.5% |
| HUD only | 4% | 0.56 | 0.80 | 1.8% | 0.8% |
| Inventory open | 9% | 0.41 | 0.69 | 5.3% | 2.8% |
| Crafting window open | 16.6% | 0.72 | 0.89 | 4.6% | 1.8% |

At today's balance: 2% to 6% of a frame with the JIT, 1% to 3% with only the faster interpreter. If the rest of the
engine becomes three times faster (the project's aim) and the Lua time stays, the Lua share f becomes f / (f + (1 -
f)/3): 7.4% becomes 21%, 9% becomes 25%, and the JIT saving becomes 8% (drive route), 15% (inventory open) of the new frame (interpreter
only: 4% and 8%). The tail also improves (p99 of the UI frames halves). The per-zombie mod handlers (section 3) gain
the least (C/B 0.62 for the mod set, 0.73 for the shipped events) because the call boundary dominates them.

## 7. Patchability of a LuaJIT variant

Step 2.8 is exploring the full port (JIT kept, assembly changes accepted); this section only states what the
measurements imply and what a minimal variant is.

What the four stock-5.1 patches would touch in LuaJIT (checked against the vendored `luajit-src` 210.7.4 sources):

| Behaviour | Stock 5.1 patch | LuaJIT places that implement it |
|---|---|---|
| Insertion-ordered `pairs` | 73 lines in `ltable.c`, `lobject.h` | `lj_tab.c` (node layout and `lj_tab_next`), `lj_tab.h`, the `ITERN`/`next` fast paths in each `vm_*.dasc` assembly file (x64, x86, arm64, arm, ppc, mips: 7 files), `lj_record.c` and `lj_ffrecord.c` (they record `pairs`/`next` by node index), `lj_snap.c`, `lj_trace.c`, the inlined hash lookup and store in `lj_asm*.h`. Hard: it changes the node layout the JIT inlines. |
| Java `%` | 1 line in `luaconf.h` | `BC_MOD` and the modulo helpers in every `vm_*.dasc`, `lj_vmmath.c`, `lj_opt_fold.c`, `lj_opt_narrow.c` (integer narrowing of `%`), `lj_opt_split.c`, `lj_record.c`, `lj_asm.c`, `lj_ircall.h`, constant folding in `lj_parse.c`. Hard: the JIT folds and narrows `%` in several passes. |
| Java number text | 51 lines in `luaconf.h`, `lobject.c` | `lj_strfmt_num.c`, `lj_strfmt.c`, `lj_buf.c`, plus `lj_ffrecord.c` and `lj_opt_fold.c` where `tostring`, `..` and `string.format` are recorded and folded to call those functions. Moderate: C code only, but the fold rules must not constant-fold with the old text. |
| Numeric suffix | 6 lines in `llex.c` | `lex_number` in `lj_lex.c` (before `lj_strscan_scan`). Easy. |

Other differences from the 2.5 probe that LuaJIT adds: the lexer accepts `goto` and rejects unknown escapes
(`lj_lex.c`: `LJ_ERR_XESC`), `ffi`, `jit` and `bit` globals exist, `string.format("%s", t)` honours `__tostring`, the
`#` operator differs for tables with holes, and string hashing is randomised per run (hash-order `pairs` changes
between two runs of the same binary, which broke the determinism check in 2.6).

**A minimal LuaJIT variant** (lexer patches only, ffi and jit globals disabled) would be:

1. Numeric suffix in `lex_number`; accept unknown escapes; drop `goto` as a keyword (`lj_lex.h`) and `\x`, `\z`,
   `\u{}` escape meaning to match the game (`\x41` is the text `x41` there).
2. Run `stdlib.lua` and the surface shim, remove `ffi`, `jit`, `bit`, `package.loaded.jit*` after start (keep a private
   reference to `jit.off` for a safety switch), fix the `%s` rule in `lj_strfmt.c` (small).
3. Number text in `lj_strfmt_num.c` (moderate, optional for a first cut).

That variant still has hash-order `pairs` (not even run-to-run stable), C `%`, and no insertion order. Its gain would
be the numbers in section 3. What it would break, from the 2.6 evidence: about 27% of the shipped `pairs` loops (168
of 622) have an order-visible body, 43 of them build menus and lists in `pairs` order, and one foraging data table
takes different numbers depending on the order. Those are differences a player or mod author sees, so a lexer-only
LuaJIT cannot be a default runtime under the parity rule. An opt-in "fast mode" would have to warn about the menu
order, which is a poor trade for a 2% to 6% frame gain.

Cost of carrying it anyway: a second VM in the compat suite (every probe, load and mod run twice), a second set of
patches against a moving upstream (LuaJIT 2.1 is a rolling branch, unlike the final 5.1.5), an unstable-order build
that the determinism and desync plans cannot use, and `mlua` feature selection at compile time (separate binaries).

## 8. Recommendation

**Do not carry a LuaJIT variant now. Ship the patched stock Lua 5.1.5 only.**

Numbers behind it:

- The gain exists and is large on Lua-heavy UI code (JIT on: UI frames 0.41 to 0.72 of the time, events 0.61 to 0.73,
  mod handler loop 0.62) but is only 2% to 6% of a frame at today's Lua share (4% to 17%), 5% to 15% if the rest of
  the engine becomes three times faster, and about half of that without the JIT.
- The patched 5.1.5 costs the same speed as the stock one (B/A 0.95 to 1.06), so the parity patches are not a speed
  problem; their cost is memory (+33% allocation, +20% to +33% table memory) and a longer GC tail on allocation-heavy
  frames.
- LuaJIT cannot match the game's table order, `%` or number text without changes in its assembly interpreter and
  trace recorder, and the plain lexer-only variant fails parity where players see it.
- The bridge boundary is not what the JIT is stopped by (no host-call aborts), but the call itself is the same speed
  on every VM, so any frame dominated by real bridge cost (the real bridge is heavier than this fake one) gets little
  from LuaJIT.

Triggers to reopen (any one, measured):

1. Step 2.8 produces a LuaJIT build that passes the probe battery (at least the 665 of 751 of the patched 5.1), the
   randomised table-order model check with the JIT on and off, and is still faster than the same build interpreted.
2. In a Rust-engine frame the Lua share of the game thread (events plus UI plus timed actions) is above about 15%
   and Lua time, not the bridge, is the largest remaining item.
3. A scene with many mod per-zombie handlers is slower than the target even after the call boundary is optimised
   (per call 0.2 to 0.3 us here, mostly the Rust-to-Lua call, which no VM choice removes).

Cheaper wins to try first (not measured here): retained-mode caching of the UI the way PZ_Optimization does (it cut UI
share by 2 to 5x), porting the hottest gameplay Lua to Rust under the toggle rules in `docs/design/lua.md`, and
calling one Lua function per batch of zombies instead of one per zombie where mods allow it.

## 9. Limits, stated plainly

- **The fake world is not the game.** Engine objects answer from slots, not from a simulation; lists are short; draw
  calls are no-ops; there is no layout, clipping, texture or font engine; text width is seven pixels a character. The
  real bridge converts, checks and allocates more per call, so bridge-bound shares are underestimates and JIT gains
  on real frames are probably smaller than the UI ratios here. The ratios are for these workloads, not for the game.
- **Workloads are a sample.** UI: inventory page, HUD pieces, context menu, a toolkit list, a busy mix. The real
  crafting window was not built (it needs the recipe script objects); a toolkit list stands in. The loot page failed
  in the fake world and a second inventory page replaced it. Timed-action completion (sounds, animations) is not run.
  Events: the shipped per-tick handlers are tiny; per-zombie cost is mod-only and depends on which mods are chosen
  (10 of 233 installed, picked for having per-tick handlers and loading without hanging).
- **Pruned handlers.** 9 mod handlers were removed because they raised errors on their first calls. That removes
  their cost; a handler that errors every tick costs milliseconds (traceback building), so unpruned numbers would
  have been meaningless.
- **Stubs.** Anything the fake world does not define is a cheap stub; stub reads per tick: 0 to 14 in all shipped
  workloads, 50 in the mod set. Their cost (about 30 ns each) is inside the numbers.
- **Guessed methods.** Methods nobody defined are answered by a guess and listed in each result file; most are
  options-related getters. A wrong guess changes the path a function takes, equally on all VMs.
- **Same-VM comparisons only.** C and D lack the four patches (they load two fewer shipped files, hash-order
  iteration), and the hash-order `pairs` can make the workload take a slightly different path. A patched LuaJIT
  would be a little slower than C.
- **Machine.** AMD Ryzen 9 9950X3D, one core per run, boosting; the CPU was idle while the load average read 7 to 9
  (blocked IO). The second pass (artificial load) is noisy; only its large ratios are used. No run was discarded; no
  run had a game process alive. Absolute microseconds do not transfer to another CPU.
- **Kahlua was not measured** (addendum of 2026-11-04 below measures it for 2 of the 12 workloads). The speed of the game's own interpreter relative to patched 5.1.5 is unknown for the rest, which
  weakens the whole-frame conversion; the conversion assumes they are equal.
- **Warm-up is excluded**, so first-use costs (JIT compilation, one-time caches) are not in the tables. Interpreter
  startup for LuaJIT was shorter (load 167 ms against 222 ms for 5.1 at the same files).
- **Each result is one Lua state.** The Lua state is rebuilt on a reload; JIT traces are lost at that point.

## Reproduce

    cd spikes/lua-load
    # build A, B, C as in section 1
    python3 -I analysis/pertick_driver.py run --out ../../.local/spikes/lua-load/pertick/main.jsonl --reps 7 \
        --workloads events_tick,events_periodic,timed_update,timed_lifecycle,ui_hud,ui_context --ticks 20000 --warmup 5000
    python3 -I analysis/pertick_driver.py run --out ../../.local/spikes/lua-load/pertick/main.jsonl --reps 7 \
        --workloads ui_inventory,ui_crafting_list,ui_combined,micro_pure,micro_bridge --ticks 2000 --warmup 800
    python3 -I analysis/pertick_driver.py run --out ../../.local/spikes/lua-load/pertick/mods.jsonl --reps 7 \
        --workloads events_mods --ticks 600 --warmup 300
    python3 -I analysis/pertick_driver.py summary ../../.local/spikes/lua-load/pertick/main.jsonl
    # JIT recorder and per-handler profile, one run
    ../../.local/spikes/lua-load/target-luajit/release/lua-load-spike --pertick ui_inventory --ticks 3000 --warmup 1500 --jit-trace
    ../../.local/spikes/lua-load/target-all/release/lua-load-spike --pertick events_tick --ticks 3000 --warmup 1500 --profile

Raw results (one JSON line per run, with load average, pinned core and the fake-world report) are under
`.local/spikes/lua-load/pertick/` (not in the repository).

## Addendum 2026-11-04: the original's interpreter measured (2 of the 12 workloads)

Role: harness author (measurement, Track C). Question (owner expectation, not a measurement): is our Lua VM (patched LuaJIT, JIT on)
more than 5x faster than the original's own interpreter (Kahlua) in run time and memory? Result tables and reading are in
[parity-cost](../../performance/parity-cost.md), "Lua against the original's own interpreter". Summary: `micro_pure` 5.8x (mean) /
11.6x (median tick) faster with the JIT on and 2.5x / 4.4x with it off; `micro_bridge` 3.0x with the JIT on; allocation per tick of
`micro_pure` 4.5x lower. **Ten workloads are not measured.**

How: `tests/oracle/lua_speed/server_bench.lua` runs in the stock dedicated server through the `explore` scenario (one process, the game
thread, scratch cachedir, private port 21261, silent, one server at a time, stopped by `quit`). It times plain Lua with the game's
clock `getTimestampMs` (1 ms steps), in batches of at least 200 ms; 4 s of warm-up excluded; 8 passes of 10 batches per workload,
every batch mean written out. `micro_pure` is the text of `defs.micro_pure` of this spike plus one added `return acc` (checked with a
diff; the added value is the validity check: it must grow linearly with the tick count). `micro_bridge` keeps the loop shape (1,000
iterations of two number getters and one boolean getter, then 200 setter calls) but calls real game objects (`Vector2`, `ArrayList`)
through the real reflection bridge, because the spike's fake userdata do not exist in the server. Ours: the unchanged step 2.7
binary built for step 2.8 (`pertick_build.sh`; `.local/ljp-pertick/target-E`), variants E (patched LuaJIT, JIT on) and F (JIT off), run
by `pertick_compare.py` with `--max-wait 0` (another agent's game process was running; nothing of ours overlapped it in time on the
same cpu: the driver pins to the idlest cpu). `tests/oracle/lua_speed/run_server.py` also records the server's resident memory every
second and its JVM command line; `summarize.py` prints the table.

Findings that matter beyond the numbers:

- **Clock resolution**: 1 ms. At 163 us a tick, a 1,036-tick batch is 169 ms, so the clock step is 0.6% of a batch; the rounds differ by
  1 ms steps (0.97 us per tick), visible as the quantised round series.
- **Java warm-up**: the 4 s warm-up batch averaged 172 to 193 us per tick (micro_pure) and the 80 later batches 161 to 166; the Java
  side is in steady state before the first timed pass (pass 1 within 3% of pass 8 in both runs, no trend). The start of the server is
  not measured.
- **Memory function**: the server's `collectgarbage("count")` is the whole Java heap in use (1.27 GB just after start, 1.14 GB after
  `collectgarbage("collect")`), not a per-Lua figure. Allocation per tick is therefore heap growth over a window with no collection;
  ZGC moves in 2 MB pages, so windows of 200+ MB were used and any window in which the heap shrank was dropped (3 of 12 and 1 of 12
  windows were dropped). The bridge loop allocates 105 KB a tick in the original (boxed numbers).
- **Mean against median**: our per-tick mean is about twice our median tick for `micro_pure` (28.3 against 14.1 us) because the
  incremental collector runs on the same thread; the server side can only be timed in batches, so the mean is the comparable figure
  and the median-tick ratio is the optimistic one. The JVM's collector work runs on other threads and is not in the server's
  game-thread time. Under this load our run-to-run spread is wide (mean 25.7 to 41.4).
- **Server JVM**: Zulu OpenJDK 25.0.1, `-Xms2048m -Xmx2048m -XX:+UseZGC -XX:-OmitStackTraceInFastThrow`, tiered compilation defaults
  (the oracle runner's start line, not the 3 GB of the install's launcher file).
- **Condition**: load average 15 to 20 at the time (IO wait 18%, cpu 75% idle, 32 logical cpus; the step 2.7 pass ran at 7 to 9). Not a
  quiet pass: ratios are for this condition and a rerun when quieter should lower our mean. Server runs and our runs were done within
  one hour, one after the other.

Why only 2 of 12, and what the rest needs: the other ten run the shipped client Lua (the UI toolkit, the timed-action classes, the event
handlers) over a fake engine whose objects are Rust userdata (`__defclass`, `__new`, `__list`, `__fire_each`). The stock server does not
load the client files (it loads `shared` and `server`; `require` of a client file does work, tested for `ISUI/ISUIElement`), the fake
engine would have to be rewritten in Lua (about 150 lines for those five host functions, then the same fake-world and workload files
could run unchanged on both sides), it would have to replace real globals (`Events`, `getTexture`, `getCore`, ...) of the live server
for the length of the run and restore them, and the stub-global mechanism of the prelude (a metatable on `_G`) has to be tried on
Kahlua. The ours side would then also have to run the Lua-hosted fake world (a plain `luajit`-class runner or a new spike mode), which
removes the Rust bridge cost from our numbers, so the result would be a Lua-versus-Lua comparison with the bridge measured separately.
That is a day of work, not done here. The events_mods workload needs the 10 Workshop mods loaded on the server and is the last to port.

Raw outputs (not committed): `.local/lua_speed/ours_micro.jsonl` (70 runs), `.local/lua_speed/server_run2.json` (resident memory series,
JVM command line, load), golden folders `.local/golden/explore/20261105T025209Z-c708d4` and `.../20261105T025647Z-e23ec4`.

Reproduce:

    python3 tests/oracle/lua_speed/run_server.py --cpus 18-22,24,25 --port 21261 --out .local/lua_speed/server_runN.json
    python3 -I spikes/luajit-patches/analysis/pertick_compare.py run --out .local/lua_speed/ours_micro.jsonl --reps 7 \
        --workloads micro_pure,micro_bridge --ticks 20000 --warmup 5000 --max-wait 0 --tag lua_speed
    python3 tests/oracle/lua_speed/summarize.py --server <golden folders> --ours .local/lua_speed/ours_micro.jsonl
