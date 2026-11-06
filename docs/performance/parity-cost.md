# What parity costs

Owner point (2026-11-04): matching the original exactly is not free. It costs memory and run time that a freer design would not pay.
This page lists each cost that parity forces, with what has been measured, so the price is visible and a decision to keep, soften or
offer an opt-out is made on facts. Speed is judged by the benchmark gate in [approach](approach.md); parity is judged by the harnesses.
Neither replaces the other.

Rule for this page: only measured numbers and their source. Where nothing is measured, the row says so.

## Two baselines (owner note, 2026-11-04)

A parity cost can be measured against two different things, and only the second decides whether it matters:

1. **Against the software we build on** (stock LuaJIT, a stock library). A parity patch can make our version slower or larger than
   this baseline, for example the Lua rows above. That is the cost of parity, and the table above reports it.
2. **Against the original game's own implementation** (its Java interpreter for Lua, its Java world and entity code). This is the
   comparison a player sees. Owner expectation: even where we are slower than the software baseline, we are probably still more than
   5x faster than the original's implementation, in run time and in memory. **For Lua this is now partly measured (2026-11-04,
   below): 2 of the 12 workloads, and the expectation is not confirmed as a general statement.** For every other area nothing is
   built yet, so it stays an expectation.

### Lua against the original's own interpreter (measured 2026-11-04, 2 of 12 workloads)

Setup: the same Lua text timed inside the stock dedicated server's Lua interpreter (the game thread, through the `explore`
scenario, `tests/oracle/lua_speed/server_bench.lua`) and in our spike runner (`spikes/lua-load` per-tick benchmark built against the
patched LuaJIT tree, variants E = JIT on and F = JIT off, plus B = patched Lua 5.1 and C = stock LuaJIT for reference). Two server
processes (each: 4 s warm-up excluded, then 8 passes of 10 batches; a batch is about 1,000 ticks of micro_pure and 600 of the bridge loop,
at least 200 ms, so the 1 ms clock step is under 0.5%); 7 runs of 20,000 timed ticks after 5,000 warm-up ticks for each of our
variants. Server JVM: Zulu 25.0.1, `-Xms2048m -Xmx2048m -XX:+UseZGC`, tiered JIT at its defaults. The Java side was in steady state
after the 4 s warm-up (pass 1 equals pass 8 within 3%, both runs). Machine: 32 logical cpus, 75% idle, 18% IO wait, load average
15 to 20 (blocked IO of the desktop and other agents' game processes, not cpu use; the step 2.7 pass ran at 7 to 9), server pinned to
7 idle cpus, ours to the idlest cpu. Server and ours ran in the same hour, one after the other, never together.

| Workload | Original (Kahlua, server) | Ours JIT on (E) | Ours JIT off (F) | Patched 5.1 (B) | Original / E | Original / F | Original / B |
|---|---|---|---|---|---|---|---|
| `micro_pure` (tables, strings, closures, method calls) | 163 us (161 to 165, 2 runs) | 28.3 us mean (25.7 to 41.4); 14.1 us median tick | 64.6 us mean; 37.1 median tick | 94.7 us mean; 55.2 median tick | **5.8x on the mean (3.9x to 6.4x over the runs), 11.6x on the median tick** | 2.5x (4.4x) | 1.7x (3.0x) |
| `micro_bridge` (3,200 Lua-to-engine-object calls) | 308 us (306 to 309, 2 runs); real Java objects through the reflection bridge | 102.8 us mean (98.7 to 123.1) | 123.0 us | 129.7 us | **3.0x** | 2.5x | 2.4x |
| the other 10 (events, timed actions, UI frames, mod event tick) | **not measured** | | | | | | |

Memory (Lua-visible allocation per tick; the original's figure is growth of the whole Java heap through the server's
`collectgarbage("count")` over windows with no collection in them, so it has the 2 MB page granularity of ZGC; ours is Lua allocation
with the collector stopped):

| Workload | Original | Ours JIT on (E) | Ours JIT off (F) | Patched 5.1 (B) | Original / E |
|---|---|---|---|---|---|
| `micro_pure` | 210.5 KB and 211.0 KB per tick | 47.1 KB | 75.7 KB | 108.6 KB | **4.5x** (2.8x against F) |
| `micro_bridge` | 105 KB per tick (boxing of every number crossing the bridge) | 0 (the fake objects return numbers without allocating) | 0 | 0 | not a ratio: the real bridge of ours is not built |

Whole process, for scale only (not a VM comparison): the stock server reached 2.8 GB resident (heap fixed at 2 GB by its start
options, 2.0 GB resident 3 s after start); our per-tick runner is 51 MB resident with all 1,395 shipped Lua files loaded and 88 MB
after 25,000 ticks of `micro_pure`. The server also carries the whole game; the runner carries only a fake world.

Reading, without rounding up:

- **5x holds for `micro_pure` with the JIT on, and only just on the mean** (5.8x; the range over our 7 runs is 3.9x to 6.4x because
  our collector runs on the same thread and the machine was busy). On the median tick it is 11.6x. With the JIT off it is 2.5x on the
  mean (4.4x on the median tick), so it needs the JIT.
- **It does not hold for the bridge loop: 3.0x with the JIT on, 2.5x off.** The original's reflection bridge costs about 95 ns a call
  here; ours costs 32 to 38 ns a call with fake objects that are cheaper than real engine objects will be, so this ratio will move
  toward 1 as the real bridge is built. This is the one number here that can get worse.
- **Memory is 4.5x lower with the JIT on, not 5x**, and 2.8x with it off; the bridge loop allocates in the original and not in our
  fake world (not comparable until the bridge is real).
- **The other 10 workloads (all the shipped-Lua ones) are unmeasured**, because the stock server does not load the client's UI Lua
  and the workloads depend on a fake engine written as Rust objects; see the addendum in `docs/plans/spikes/lua-pertick.md` for what
  porting them takes. They mix the two measured cases (in the fake world 3% to 8% of UI time is bridge calls), so no ratio is
  claimed for them. Do not quote "5x" for Lua anywhere until they are measured; what is supported is "about 3x to 6x on the two
  micro workloads, with the JIT on".
- The ratios are against stock Kahlua on this machine in this load. A lower-load repeat should move our mean toward the median.

So the gate stays the benchmark against the stock install, and the way to confirm the owner's expectation is to measure it:

- **Lua:** run the same per-tick workloads of step 2.7 on the original's interpreter (through the oracle server with a measuring mod)
  and on our patched LuaJIT, report time and memory per workload. Done for 2 of the 12 on 2026-11-04 (section below); 10 still open.
- **Everything else:** the benchmark gate scenarios (dense-horde city walk, storm weather, long idle with many chunks, vehicle drive)
  record frame or tick time, tail latency and peak memory for stock and for us; the ratio is the number to quote. Do not quote "5x"
  anywhere (README, release notes) until a gate run shows it.

## Lua VM (measured, spike 2.8, [notes](../plans/spikes/luajit-patches.md))

| Behaviour kept for parity | Cost | Who pays | Opt-out possible? |
|---|---|---|---|
| Tables iterate in insertion order (patch 0001, layout 0018) | Memory (measured with `collectgarbage("count")`, bytes per table, stock / before / now): empty table 66.5 / 82.5 / 66.5; `{1,2,3}` 98.5 / 114.5 / 98.5; `{x=,y=,z=}` 162.5 / 210.5 / 202.5 (+25%); eight fields 258.5 / 338.5 / 330.5 (+28%); 100 string keys 3,141 / 4,181 / 4,173 (+33%). Arrays cost nothing extra now; the remaining cost is 8 bytes per hash node for the order links and 8 per table with a hash part. Time (JIT on, relative to stock, 2026-11-04, load average 16, median of 3 rounds): `pairs` 0.92 to 1.19x, string-key fill and lookup 1.15x, small records 1.08x, delete and re-insert 1.16x (the first 5.1 prototype was up to 1.48x); in compiled code appending to an array costs a helper call for the order bookkeeping: `t[i] = v` fill 3.1x stock, still 2.6x faster than interpreted | Every script that builds or fills tables | Not without changing what scripts see (order-dependent results, see the compatibility rule). Only as an explicit opt-in extension that is off by default and outside `faithful` |
| `#t` is the game's binary search over the array part (patch 0008, shortcut 0020) | `t[#t+1] = v` and `table.insert(t, v)` for 1,000,000 elements in compiled code, JIT on, ms (stock / patch 0008 alone / now): 1.9 / 34.6 / 4.5 (18x stock before, 2.4x now); `table.insert` 1.8 / 34.4 / 4.2. The shortcut keeps a "dense" flag with the bound of the live array keys (set when the array part is rebuilt, kept while elements are appended or the last one is removed, dropped by any other store of nil or by the collector clearing a weak slot) and otherwise starts the same search from a guess whose probes are read together; results are checked identical to the old search on 6,000 + 6,000 random operation sequences and by the model, difference and border tests | Scripts that append to very big arrays | n/a (no behaviour change) |
| Java-style `%` on floating-point numbers (patch 0004) | About 8x slower than stock in compiled code (7.9x re-measured; equal to interpreted: it is the hardware's exact remainder instruction, about 6 ns). A faster exact method needs hardware fused multiply-add and its detection, or a scaled integer path that is exact only for some operands; judged not worth the risk: the shipped Lua has 61 `%` sites, mostly on integers, which are unchanged | Scripts with heavy floating-point `%` | Same |
| Java-style number text (patch 0003) | Shortest-digit printing instead of C `%.14g`: re-measured 2026-11-04 at 0.72 to 0.96 of stock for `tostring` of fractions and integers and 1.03 to 1.11 for concatenation with numbers (not slower than stock) | Scripts that turn numbers into text | Same |
| `tostring` of an object with `__tostring` (patch 0011) | A trace through such a call aborts, the loop runs interpreted; not changed: the result of the metamethod has to be converted to text when it is not a string, which the recorder cannot do after a tail call | Loops that call `tostring` on classes with `__tostring` | Same |
| Error texts in the game's wording, call depth limit, `-0` and NaN as table keys (patches 0024 to 0027, measured 2026-11-05) | `ljp bench`, JIT on, median / minimum of 9 rounds in ms, patches to 0023 against 0027, two alternating runs, load 12 to 14: string-key fill 200k 46.9 / 41.1 and 47.1 / 41.1 against 52.9 / 49.0 and 46.0 / 39.6; small objects 300k 25.6 / 13.3 and 18.2 / 12.1 against 23.2 / 12.8 and 22.9 / 11.5; delete + reinsert 9.2 / 9.1 and 10.1 / 9.8 against 9.9 / 9.5 and 9.6 / 9.4; method calls 3e6 1.12 against 1.15; array fill, appends, modulo and number text equal within 5%. The two runs cross over, so the differences are noise. Not on a hot path: the texts are made only when an error is raised; the depth guard traps a few dozen times per descent, never per call; a table access with a number key costs one test of the index for zero in the interpreter and a 64-bit compare in compiled code | Scripts that raise errors in a loop (a `pcall` that fails a million times pays the text making and the class lookup of the library name, about 1 to 3 microseconds) | No: the texts are the observable behaviour |
| No `-0` at run time (patch 0028, measured 2026-11-05) | `ljp bench`, JIT on, ms, 3 rounds, patches to 0027 against 0028: independent multiplications 2e7 10.0 / 10.6 (+6%, noise range), divisions 15.1 / 15.0, dot product and length 8.0 / 8.3, `math.floor` + `math.ceil` 20.2 / 21.8 (+8%); **a chain of multiplications that each wait for the one before (`x = x * c`) 11.4 / 22.7 (2.0x)**: the added `+ 0.0` is a second dependent floating-point operation (4 cycles of latency); interpreter, same chain 45 / 56 (+23%), every other interpreted case within 2%. Per-tick workloads (12 of step 2.7, 5 interleaved repeats each, load 13): JIT on 0.99 to 1.07 of before (median of the ratios 1.03; `events_mods` 0.99, `micro_pure` 1.00, `ui_inventory` 1.04, `ui_hud` 1.07, `micro_bridge` 1.11 is the noisiest workload), JIT off 0.98 to 1.05 (`micro_bridge` 0.79 is noise). The method is the cheapest correct one found: one add after the operations that can make -0 from other numbers (multiplication, division, remainder, rounding, power), none after addition or subtraction; two instructions in the interpreter; no extra IR instruction in compiled code (the add is part of the multiply's code, so loop optimisation and sinking are unchanged). Five rewrites that turned `x*1`, `x/1`, `x*-1`, `x/-1`, `x*2` and `x^1` into a copy, a sign flip or an addition had to go; they cost nothing measurable | Scripts with long dependent multiplication chains in hot loops (exponential smoothing, `x = x * 0.99`); everything else is inside the noise | No: `t[math.ceil(-0.5)]` must find `t[0]` |
| Strings of UTF-16 units (patches 0029 to 0034, measured 2026-11-05) | ASCII text keeps its bytes and its length: a flag in the string object is set when the string is created (a pass over the bytes, 8 at a time) and tested before `#`, `sub`, `byte`, `char`, `find`, `gsub` count anything. `ljp bench`, JIT on, ms, 3 rounds, load 12 to 17 (noise 10% to 20%): `#`, `sub`, `byte`, `upper` in a compiled loop 3e6 39.7 / 45 (+15%: one guard per string that changes each iteration); `find` and `gsub` on ASCII text 5e5 118 / 146 (+23%; 183 before the matcher's ASCII path was tuned; the per-character cost is a test for a byte of 128 or more); string creation and concatenation, table and number text cases unchanged within the noise. Non-ASCII text is decoded and counted per call: the same string operations on text with accents run 8x slower than the old (wrong) byte operations in the interpreter (6.2 against 49 ms for 5e5 iterations, 100 ns per operation; no unit-length cache) and a compiled trace recorded on ASCII text leaves through its guard when other text comes. Per-tick workloads, patches to 0028 against 0034 (12 of step 2.7, 5 interleaved repeats, JIT on, load 14 to 15): `events_mods` 0.99, `events_periodic` 0.98, `events_tick` 1.01, `micro_pure` 0.92, `timed_lifecycle` 1.04, `timed_update` 1.00, `ui_combined` 1.01, `ui_context` 1.00, `ui_crafting_list` 1.00, `ui_hud` 0.97, `ui_inventory` 0.97: no measurable change; `micro_bridge` 1.26 on 5 repeats and 1.07 on 9 (its runs are bimodal, 96 to 107 us or 136 to 158 us, in both builds; the fastest run is 96.4 against 96.8). Memory: no change to the string object (the flag uses the high bit of an existing byte); a character beyond the Basic Multilingual Plane takes 6 bytes (two units of 3 bytes) | Scripts that handle translated text; ASCII scripts pay the guards only | No: `#"é"` is 1 and `upper` changes accented letters in the original |
| Coroutine rules (patches 0035 to 0044, measured 2026-11-05) | `ljp eval` micro cases, JIT on, best of 5, ms, load above 8 (a fuzz campaign ran): resume/yield round trips of a shallow generator 5e5 9.1 / 9.5 (+4%); create + resume + finish 2e5 20.8 / 21.7 (+4%); a yield from depth 20 8.6 / 15.7 for 2e5 yields (+35 ns each: the fast `yield` asks a C function that walks the coroutine's frames for protected calls and handler frames); `pcall` of Lua and native functions, tail calls, `table.sort` with a Lua comparator: unchanged within the noise (the success path of a protected call tests one global word at its return). A native function called last by a trace's root frame is no longer compiled (the trace aborts): a function that ends with `return tostring(x)` and is the root of a function-entry trace stays interpreted at that call, the same call inside a hot loop or another traced function is compiled as before. Memory: lua_State +16 bytes (flag and parent pointer), global state +32 | Scripts that use coroutines, `pcall` around yields, or end functions with native calls | No: the game's defects, kept (Y7, Y10 to Y14) |
| Math routines of the JRE's `StrictMath` and the game's digits of `%e %f %g` (patches 0045, 0046, measured 2026-11-05) | `ljp eval`, JIT on, 3e6 calls per case (300,000 formats), seconds, best of 2 runs, stock C library (patches to 0044) / fdlibm (0045) / fdlibm and ported format (0046): `sin` + `cos` 0.039 / 0.028 (0.7x), `exp` + `log` 0.014 / 0.025 (1.8x), `x ^ 1.5` 0.020 / 0.077 (3.9x, about 19 ns more per call), `atan2` 0.026 / 0.016; `string.format('%.2f')` 0.022 / 0.022 / 0.032 (1.45x), `%g` 0.028 / 0.028 / 0.035, `%.17g` 0.032 / 0.032 / 0.073 (2.3x) | Scripts that call `exp`, `log` or `pow` in a tight loop; scripts that format numbers (a `%.2f` costs about 33 ns more per call, a `%.17g` about 140 ns) | No: the digits are the parity |
| The rest (lexer rules, library surface, text to number, host-layer `pcall`) | No measurable cost recorded; the host-layer `pcall` keeps the stock fast path for success (1e6 successful calls 0.5 ms with the JIT, 31 to 36 ms interpreted, 2.2x stock interpreted) | none | n/a |

Net effect measured on the 12 per-tick workloads of step 2.7: on a quiet machine (load 6 to 7) patched LuaJIT with the JIT on ran at 0.96 to 1.06 of stock LuaJIT with the JIT on, 0.38 to 0.92 of its own interpreted time, and 0.25 to 0.87 of the patched Lua 5.1. Re-measured 2026-11-04 with the series up to 0020 on a busy machine (load 16 to 27, 7 interleaved repeats): 0.92 to 1.10 of stock with the JIT, 0.39 to 0.95 of its own interpreted time, interpreted 0.97 to 1.40 of stock interpreted (`micro_pure` is the 1.40, as before); `timed_lifecycle` (1.10) and `ui_combined` (1.05) are the noisy ones, their repeats spread by 1.5x. Lua is 4% to 17% of the original's
frame, so these costs sit inside a minor part of the frame. Not yet measured: the cost of the patches under a real game load (the shipped
Lua running the world), which needs the engine.

## Other parity costs (not measured yet; write the number here when measured)

| Area | Parity behaviour that may cost | Status |
|---|---|---|
| Entities and world storage | Keeping per-square object lists in the original's order, the packed store with entity promotion, handles with generation and kind (12 bytes) | Edit-rate and lookup costs measured in the storage spikes (`docs/plans/spikes/entity-store.md`): resolve plus access 17.5 ns, direct spawn 48.8 ns at 1,000,000 entities. Total memory per square not yet measured |
| Rendering | Exact depth rule and final pass, late pass, cut-away and stack rules, per-pixel tie handling | No frame-time measurement yet. Offscreen renders run on the GPU; no gate scenario has been run |
| Simulation | Fixed tick rates (server 10 Hz, client 60 Hz) with no catch-up, original update order | Not measured (the sim is not built) |
| Net protocol | Original byte layout, exact packet checks | Codec speed not measured |
| Saves | Original file format read and written as is | Not measured |
| Erosion | Exact draw table (8,100 numbers) and noise | Table size is small; run time not measured |

## What the owner can choose per cost

1. **Accept the cost** (default): it is small against the whole frame and the original pays it too.
2. **Offer an opt-in extension** that drops the behaviour, off by default, never in `faithful`, with its own switch
   ([extensions](../plans/extensions.md), [engine-settings](../design/engine-settings.md)). Anything that changes what mods or data
   can see must stay opt-in and documented as leaving parity (compatibility rule in [parity-policy](../design/parity-policy.md)).
3. **Make it cheaper without changing behaviour** (the usual first move): a faster algorithm, a cache, a different layout behind the
   same results. Preferred whenever possible; the harnesses must stay identical.

## When to revisit

- When the first full-load benchmark exists (benchmark gate): fill in the second table and decide per row.
- If any single parity cost is above about 10% of frame or tick time in the gate scenarios, or doubles the memory of a store, it gets
  an entry in the roadmap with options 2 and 3 considered. (The 10% figure is the noise floor named in `approach.md`, not a measured
  budget.)
