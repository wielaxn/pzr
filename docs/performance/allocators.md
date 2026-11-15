# Allocators: glibc, jemalloc, mimalloc, rpmalloc (queue task MEM9)

Role: implementer, Track C. Measured 2026-11-14 on the development machine (Ryzen 9 9950X3D, 32 threads, 60 GB, RTX 5080), other agents running at the same time (load average 2 to
20 over the day). Owner priority: **speed first, memory only needs a middle-ground margin**. Rule of this page ([parity-cost](parity-cost.md)): measured rows and their source only.
The allocator changes where bytes live and how fast they are handed out, never what the program computes: no picture or rule differs (the whole `solo_flow` suite, 31 tests, passes
under every feature below; the counting-allocator probes run on every one of them).

## What was built

`pz-allocator` (`crates/libs/allocator`) names the allocator of a build by Cargo feature; the client installs it as its `#[global_allocator]` (`crates/apps/client/src/lib.rs`, so the
client's tests and examples run on it too) and the probes' counting allocator (`pz-probe-kit`) forwards to it, so `nav` `timing`, `world_cost` and the other counting probes measure the
chosen allocator. Default build: the C library's allocator, as before. Registry row D415 (`docs/parity/deviations.md`).

| Client feature | Allocator | Crate (pinned) | Licence |
|---|---|---|---|
| none (default) | glibc malloc | std | |
| `alloc-glibc-trim` | glibc, `malloc_trim(0)` when the menu drops a world (after the Lua world is made again) | `libc` | MIT OR Apache-2.0 |
| `alloc-glibc-tuned` | glibc with `mallopt` at the start of `main`: at most 2 arenas, 128 KiB trim threshold (the same as `MALLOC_ARENA_MAX=2 MALLOC_TRIM_THRESHOLD_=131072`) | `libc` | MIT OR Apache-2.0 |
| `alloc-jemalloc` | jemalloc 5.3.1, crate defaults | `tikv-jemallocator =0.7.0` | MIT OR Apache-2.0 (jemalloc: BSD-2-Clause) |
| `alloc-jemalloc-decay` | jemalloc with `dirty_decay_ms:3000,muzzy_decay_ms:0` compiled in (MEM9b) | `tikv-jemallocator =0.7.0` | |
| `alloc-jemalloc-purge` | jemalloc, plus a purge of its free pages (`mallctl` `arena.4096.purge` after `thread.tcache.flush`) when a world is dropped and when a world has been loaded (MEM9b) | `tikv-jemalloc-sys =0.7.1` | MIT OR Apache-2.0 |
| `alloc-mimalloc` | mimalloc, crate defaults | `mimalloc =0.1.52` | MIT |
| `alloc-rpmalloc` | rpmalloc with its thread cache and global cache (`thread_cache`, `global_cache`) | `rpmalloc =0.2.2` | MIT OR Apache-2.0 (rpmalloc: public domain or MIT) |

The three C allocators are built from the crates' bundled source (a C compiler is needed, `make` for jemalloc); only when their feature is on. Licences are in `THIRD_PARTY_NOTICES.md`, the
reason in `docs/dev/conventions.md` ("Third-party crates"). jemalloc's crate does not build for the MSVC target; mimalloc and rpmalloc do (not tested here).

## Results

Two build sets, because other agents' work (MEM2, MEM3) landed in the shared tree between my first and second builds and moved every allocator's numbers: the **first** set (tables 1 and 2
of the early runs, kept in `.local/alloc/results/*-first-build-set.jsonl`) agrees in direction with the final one; the tables below are the **final** set (all clients, test binaries and
benchmarks built within minutes of each other, client binary sha256 `e51b2b7f48bb...` for glibc), never rebuilt during the runs. Rows are medians over the runs named, the range is min to max.
Noise: the machine was shared; the load average at the start of each run is in the result files (`.local/alloc/results/*.jsonl`). Read nothing into a difference inside the range.

### 1. Resident memory of the window client (`mem_probe.py run --stop-after walk`, private Xvfb, `-nosound`, no swap, so footprint = resident)

MB at the end of each phase. 4 runs per row (2 for the three environment-only rows), range in brackets. `menu_idle` is 30 s at the title menu, `loading` ends at the click that ends the
loading screen, `still` is 60 s standing in the world, `walk` 30 s of walking over fresh chunks.

| Variant | menu_idle | loading end | still | walk |
|---|---|---|---|---|
| glibc (default) | 488 (479 to 497) | 1,048 (1,021 to 1,071) | 1,082 (1,037 to 1,086) | 1,104 (1,051 to 1,114) |
| glibc-trim | 490 (480 to 496) | 1,071 (1,063 to 1,076) | 1,085 (1,077 to 1,089) | 1,106 (1,097 to 1,115) |
| glibc-tuned (`mallopt`) | 479 (470 to 482) | **942** (941 to 949) | **959** (958 to 964) | **979** (974 to 989) |
| glibc, env `MALLOC_ARENA_MAX=2` and `MALLOC_TRIM_THRESHOLD_` (2 runs) | 472 (470 to 474) | 940 (938 to 941) | 959 (957 to 961) | 978 (973 to 983) |
| glibc, env `MALLOC_ARENA_MAX=2` only (2 runs) | 486 (480 to 493) | 954 (953 to 955) | 970 (968 to 973) | 994 (986 to 1,002) |
| glibc, env `MALLOC_TRIM_THRESHOLD_` only (2 runs) | 475 (474 to 476) | 970 (969 to 971) | 986 (984 to 988) | 1,006 (1,000 to 1,012) |
| jemalloc | 488 (484 to 491) | 1,038 (1,036 to 1,041) | 1,018 (1,015 to 1,020) | 1,044 (1,040 to 1,057) |
| mimalloc | 511 (510 to 526) | 1,144 (1,137 to 1,150) | 1,108 (1,097 to 1,110) | 1,136 (1,121 to 1,145) |
| rpmalloc | 544 (538 to 549) | 1,230 (1,227 to 1,232) | 1,247 (1,246 to 1,248) | 1,288 (1,281 to 1,295) |

Against the default at `still`: glibc-tuned -123 MB (-11 %), jemalloc -64 MB (-6 %), mimalloc +26 MB (+2 %), rpmalloc +165 MB (+15 %). The trim after a world drop does nothing here (the window
client drops no world before `still`).

### 2. Worlds played and dropped one after another (window-less `solo_flow` flow, `allocator_probe`; 5 rounds x 5 worlds, worlds 2 to 5 counted for times)

Resident MB after each world is dropped (and, for glibc-trim, trimmed): after worlds 1 to 5, median over 5 rounds. Every allocator ends **flat** (the leak of MEM6 stays fixed under all of them); what differs is
how much memory each keeps after a world is gone.

| Variant | after drop, worlds 1 to 5 | in a world | start to playable (boot + screens + loading frames + click) ms | loading screen's frames ms | game start (click) ms |
|---|---|---|---|---|---|
| glibc | 280, 260, 312, 265, 308 | 740 | 2,272 | 820 (732 to 1,353) | 224 |
| glibc-trim | **59, 53, 56, 55, 56** | 741 | 2,262 | 784 (741 to 1,005) | 228 |
| glibc env (both) | 237, 241, 250, 270, 258 | 651 | 2,290 | 788 (744 to 979) | 247 |
| jemalloc | 190, 200, 195, 201, 211 | 626 | **2,058** | 705 (697 to 807) | 197 |
| mimalloc | 319, 324, 326, 326, 327 | 652 | **2,015** | 678 (647 to 825) | 197 |
| rpmalloc | 374, 426, 434, 439, 440 | 795 | **2,017** | 678 (655 to 829) | 195 |

The three non-glibc allocators start a world about 10 % faster (0.21 to 0.26 s of 2.3 s, in the Lua host boot and the loading screen's Lua frames; the creation screens and the world build, 145 to 152 ms, do not differ).
The glibc variants are equal to each other. `pz-world`'s `world_cost` example (build of the map world, median of 5 builds, 3 rounds; same 85.0 MB of live heap counted by every allocator): glibc 0.70 to 0.73 s,
jemalloc 0.64 to 0.66 s, mimalloc 0.62 to 0.65 s, rpmalloc 0.63 to 0.65 s (-6 to -14 % per round).

### 3. Frame time

- **Window client** (`--timing`, the scene thread's answer time per redrawn picture over the run to the end of `walk`; the file carries the mean, p50, p90, p95 and the worst, no p99, so p95 is the
  nearest tail figure). The shared machine moved the figure by 30 % within the day: a run at load 2 gives a mean of 11.5 to 12.1 ms and a p95 of 12.9 to 15.5 ms for **every** allocator (glibc 11.7 to 11.8; glibc-trim 11.7;
  glibc-tuned 12.1; jemalloc 11.6; mimalloc 11.6; rpmalloc 11.5 to 11.6); runs at load 5 to 20 give 13 to 20 ms for all of them. **No allocator is faster or slower than the noise of 5 %.** (glibc-tuned
  reads about 3 % above glibc in the quiet runs, inside that noise; see the arena note below.)
- **Window-less game frame** (`solo_flow` game frames, 3,000 per world, the menu and game logic with the Lua, no drawing): mean 0.3 ms and p99 0.5 to 0.6 ms for every allocator; worst 0.8 to 1.0 ms. Equal.
- The Lua VM (LuaJIT) has its own allocator, so the allocator of the program cannot change it: the "Lua churn" row (250,000 tables and strings, 3 runs) is 73 to 79 ms for every variant. What the global allocator does
  change in the Lua phase is the Rust side's data (the host boot above).

### 4. Allocation micro benchmarks (`alloc_bench`, 7 patterns, median of 7 runs, machine load 6 to 7; 5 rounds interleaved; ms, range of the rounds in brackets)

| Pattern | glibc | glibc-trim | glibc-tuned | jemalloc | mimalloc | rpmalloc |
|---|---|---|---|---|---|---|
| small churn (20 M mixed small blocks) | 88 | 88 | 88 | 87 | 124 | 146 |
| live set (2 M objects, then freed) | 73 | 76 | 74 | 46 | **40** | 57 |
| tables (strings, hash map of vectors) | 53 | 53 | 53 | 49 | **39** | 40 |
| vector growth (reallocation) | **10** | 10 | 10 | 16 | 17 | 30 |
| cross thread (made on one thread, freed on another) | 179 | 178 | 289 | **73** | 139 | 169 |
| parallel churn (8 threads) | **38** | 40 | 43 | 52 | 55 | 58 |
| big blocks (4 to 9 MB, 300 made and freed) | 16 | 15 | 16 | 24 | 15 | 86 |

glibc's thread cache wins the small-block and growth patterns; jemalloc wins the cross-thread hand-over by 2.4 times (the shape of the scene thread and the update thread passing data) and the big live sets;
mimalloc and rpmalloc win the table building. rpmalloc is the slowest on three patterns (big blocks 5 times, growth 3 times, small churn 1.7 times). `glibc-tuned` pays for its two arenas on the cross-thread
pattern (1.6 times) and 8-thread churn (+15 %). A run of the same benchmark while the machine was at load 26 (kept in `micro-loaded.jsonl`) has the same order with wider ranges.
`nav` `timing` (zero allocation per route, route means 256 and 699 microseconds) is the same on glibc, jemalloc and rpmalloc inside 2 percent, and its zero-allocation assertion holds on each: the counting allocator
forwards correctly.

## Recommendation (owner priority: speed first, memory within a middle-ground margin)

1. **jemalloc** (`alloc-jemalloc`) is the speed-first pick that also stays inside the memory margin: world start about 10 % faster than glibc, the hand-over between threads 2.4 times faster, the big live sets and
   tables 1.1 to 1.6 times faster, and resident memory 6 % **below** glibc in the world (1,018 against 1,082 MB at `still`) and 100 MB lower after a dropped world; frame time equal. It is slower than glibc on 8-thread small-block churn
   (+38 %) and vector growth (+60 %); nothing in a client frame showed it. It does not build for MSVC.
2. **mimalloc** is a close second on speed (the same world start gain, the best on tables and live sets) and the one to take if a non-Linux build must stay portable, at +2 % memory in the world and 23 MB more at the menu.
3. **rpmalloc** (tested explicitly, as the owner asked): same world-start gain, but the highest memory of the five (+15 % in the world, +150 MB kept after a dropped world over glibc) and the slowest on big blocks,
   growth and small churn. Not recommended in the configuration tested (`thread_cache`, `global_cache`); the unlimited-cache and adaptive-cache builds were not tried.
4. If the 10 % of world start is not worth a dependency, **glibc-tuned** is the free memory win (-11 % in the world, no dependency, same speed in the client runs) and **glibc-trim** is the way to get a dropped world's memory
   back (56 MB after a drop against about 285 MB), at no cost seen.

The default stays glibc until the owner picks. Switching is one flag: `cargo build --release -p pz-client --features alloc-jemalloc`.

## Reproduce

```
python3 tools/perf/allocator_compare.py build                        # a client, a solo_flow test binary and alloc_bench per variant, into .local/alloc/ (targets in .local/alloc-target, builds capped at 8 GB)
python3 tools/perf/allocator_compare.py micro --rounds 5 --variants glibc glibc-trim glibc-tuned jemalloc mimalloc rpmalloc
python3 tools/perf/allocator_compare.py solo  --rounds 5 --worlds 5   # table 2 and the window-less frame times (6 GB cap, no swap, waits for 6 GB free)
python3 tools/perf/allocator_compare.py menu  --rounds 2 --stop-after walk --timing      # table 1 and the window client's answer times (mem_probe.py with its 2.5 GB watchdog)
python3 tools/perf/allocator_compare.py report                       # the tables from .local/alloc/results/*.jsonl
cd crates && cargo test --release -p pz-nav -p pz-allocator --features pz-allocator/jemalloc --test timing -- --nocapture   # the counting probes on another allocator
cd crates && cargo build --release -p pz-world -p pz-allocator --features pz-allocator/jemalloc --example world_cost
```

Every run is inside a systemd scope with a memory cap and no swap; the menu runs keep `mem_probe.py`'s 2.5 GB and growth watchdog unchanged.

## What was not measured, and why

- **rpmalloc in the first build set** (`first-build-set` files) was stopped twice by the probe's growth rule at the world's first second (508 and 503 MB in one second at 1,505 to 1,510 MB, the rule's 1,500 MB threshold plus
  the 500 MB step): rpmalloc was just over it where the others peaked at 1,350 to 1,420 MB. I did not use `--no-growth-rule`; in the final set (memory lower because of MEM2 and MEM3 in the tree) it ran through every phase.
- `mem_probe.py` phases after `walk` (`run`, `sprint`, `zoom`, `still_after`, `menu_return`, `--games 2`): not run, for time; the solo flow stands in for the world-dropped test.
- The `glibc-tuned` feature is in the window runs (table 1) and the micro benchmark; the solo-flow rows use the environment variant of the same settings, because the test harness does not call `tune_at_start`.
- Tuning of the alternatives (jemalloc decay and background threads, mimalloc purge delay, rpmalloc unlimited caches): not tried; all use their crate defaults.
- The 1,000-zombie scene (not built); modded sets; the MSVC target; a p99 of the window client's frame time (the timing file has p95).
- The Lua-heavy phase is the VM's own allocator (equal by construction); a Lua-heavy world with many live Lua objects was not made.

## MEM9b: jemalloc that gives memory back at the right moments, and not as a garbage collector (owner, 2026-11-14)

Question: jemalloc (the owner's pick) with its free memory returned soon after a world is dropped or loaded, but **not** by a steady purge: no frame hitches, no throughput loss. Two options were built and compared
with plain jemalloc and glibc-tuned. **A, configuration only**: a shorter decay of the dirty pages and none for the muzzy stage, three values (1 s, 3 s, 5 s, by the environment variable `_RJEM_MALLOC_CONF` on the plain
jemalloc binary), plus one with jemalloc's background thread; the chosen value is compiled in as the feature `alloc-jemalloc-decay` (3 s, checked equal to the environment run). **B, event driven**: the feature
`alloc-jemalloc-purge` calls `release_free_memory` (a purge of every arena after flushing the calling thread's cache, about 4.5 ms a call) at two moments only, with the default decay unchanged: when the menu has dropped a world and made the Lua
world again (`menu/lua_menu.rs`) and when the game has just been started from the loading screen (the same file). Never periodic, never per frame. (`alloc-glibc-trim` now trims at the same two moments.)
Rows of the table keep the names of the variants of the result files. Build set: a snapshot of the tree made at 19:31 (`ALLOC_SRC` of `allocator_compare.py`), so edits by other agents could not change a build during the runs; it differs
from the MEM9 build set above (more of MEM2 to MEM5 had landed), so compare rows within these tables, not with the tables above.

### Window client (`mem_probe.py run --stop-after walk`, 2 or 3 runs per row, resident = footprint, MB at the end of the phase)

| Variant | menu_idle | loading end (the click) | world_settle (+10 s) | still | walk |
|---|---|---|---|---|---|
| glibc | 486 | 1,052 | 1,075 | 1,121 | 1,105 |
| glibc-tuned | 479 | 923 | 948 | 980 | 985 |
| jemalloc (default decay 10 s) | 487 | 1,042 | 997 | 1,034 | 1,051 |
| jemalloc, dirty decay 1 s | 494 | 1,020 | 998 | 1,027 | 1,053 |
| jemalloc, dirty decay 3 s (`jemalloc-decay`) | 491 / 493 | 1,041 / 1,042 | 999 / 998 | 1,034 / 1,029 | 1,060 / 1,058 |
| jemalloc, dirty decay 5 s | 498 | 1,048 | 1,001 | 1,050 | 1,047 |
| jemalloc, decay 3 s and the background thread | 500 | 1,102 | 1,000 | 1,046 | 1,065 |
| jemalloc-purge (B) | 494 | 1,012 | 993 | 1,036 | 1,048 |
| jemalloc-decay-purge (A and B) | 486 | 1,016 | 997 | 1,024 | 1,050 |

After the exit to the menu (one run each, `--stop-after menu_return`, 20 s in the menu; resident MB at the start of the phase, then the seconds until it is within 40 MB of its end value, then at the end):

| Variant | at the exit | seconds to settle | 20 s later |
|---|---|---|---|
| glibc | 1,186 | 1.0 (the C library keeps it) | 1,175 |
| glibc-tuned | 1,083 | 1.8 | 1,067 |
| jemalloc | 1,178 | 7.8 | 956 |
| jemalloc, decay 3 s | 1,175 | 3.3 | 960 |
| jemalloc-purge | 1,169 | 2.1 | 966 |
| jemalloc-decay-purge | 1,191 | 1.6 | 956 |

**Every jemalloc variant ends at the same size**, 956 to 966 MB, 210 MB below glibc, and plain jemalloc already gets there on its own, in about 8 s (the exit's transient peak of 1,360 to 1,390 MB is the same in all). What A and B change
is only how soon: 3.3 s with the 3 s decay, 2.1 s with the purge, 1.6 s with both. At the moments before the first picture (the click) the purge variants hold 25 to 30 MB less (1,012 to 1,016 against 1,042), which
is the build's leftovers; the larger transient of the world's sprite loading comes **after** that moment, on the scene thread, and the purge at the handover cannot see it (a purge there would belong in the renderer's loading path, not in the menu).

### Window-less solo flow (5 rounds, 5 worlds, worlds 2 to 5; medians)

| Variant | resident right after a drop, MB | in a world | start to playable ms | minor page faults | user cpu ms | system cpu ms | purge call ms |
|---|---|---|---|---|---|---|---|
| glibc | 265 | 665 | 2,296 | 94,992 | 4,650 | 245 | |
| glibc-tuned | 250 | 664 | 2,292 | 94,414 | 4,625 | 245 | |
| jemalloc | 245 | 564 | 2,096 | 96,800 | 4,365 | 240 | |
| decay 1 s | 227 | 536 | 2,084 | **109,782 (+13 %)** | 4,340 | 260 | |
| decay 3 s (env) | 225 | 539 | 2,148 | 101,774 (+5 %) | 4,400 | 245 | |
| decay 3 s (`jemalloc-decay`) | 224 | 540 | 2,128 | 101,992 (+5 %) | 4,420 | 245 | |
| decay 5 s | 226 | 540 | 2,104 | 100,304 (+4 %) | 4,380 | 255 | |
| decay 3 s and background thread | 310 | 587 | 2,133 | 87,026 | 4,380 | 250 | |
| jemalloc-purge | **43** | 536 | 2,154 | **120,278 (+24 %)** | 4,375 | 275 | 4.5 |
| jemalloc-decay-purge | **41** | 534 | 2,102 | 121,091 (+25 %) | 4,335 | 260 | 4.8 |

"Right after a drop" is read at once, so a decay (which runs on later allocations) has not acted yet and the table cannot show A there; the window run above shows A over 20 s. Minor faults are the pages the program has to
touch again after the allocator gave them back (the purge variants touch about 90 MB again per world); the extra system time is 20 to 35 ms in a 4.6 s run, under 1 %, and user time is the same for every jemalloc variant (4.3 to 4.4 s,
6 % under glibc's 4.65 s): **no throughput loss**. Frame time: window-less frame mean 0.6 to 0.7 ms and p99 1.0 to 1.1 ms for all; the worst of the 3,000 frames after the click is 1.5 to 1.7 ms in the median for every variant
and has one outlier in 20 worlds for plain jemalloc (13.2 ms), the background-thread variant (12.2 ms) and the purge (23.8 ms) alike: a purge hitch cannot be told from the allocator's own now and then, and the purge call itself is 4.5 ms at the
two moments. Window client, scene-thread answer time over a run to `walk`: means 13.0 to 16.9 ms and p95 15.3 to 20.8 ms for every jemalloc variant, with the run-to-run spread (machine load 4 to 16) as wide as the spread between
variants (jemalloc 15.1, 14.8, 16.9; decay 3 s 13.7, 14.6, 13.5; purge 14.0, 13.2, 15.2; decay-purge 14.5, 13.9, 16.7 ms); the worst answer is the first picture, 394 to 512 ms in all. The micro benchmarks
(`alloc_bench`) are the same for every decay value (small churn 86 ms, tables 48, live set 43 to 46, 8-thread churn 50 to 53, cross-thread 63 to 86): a decay costs nothing in throughput; only the background thread changes
anything (big blocks 13 ms instead of 24: its thread does the purging off the program's threads, and it adds 50 to 60 MB at the click, so it is not a candidate).

### Judgement

1. Plain jemalloc already returns a world's memory after the exit (about 210 MB below glibc within 8 s). There is no steady purging in any option here, and none shows a throughput cost.
2. **A, the 3 s decay (`alloc-jemalloc-decay`) is the cheap way to get it back sooner**: settled in 3.3 s instead of 7.8 s, +5 % minor faults, no code in the menu path, no extra latency anywhere. 1 s costs +13 % faults, 5 s +4 %
   (and settles later), so 3 s is the value to use. The background thread is not worth it (more memory at the click).
3. **B, the purge, is the quickest (2.1 s, and 41 to 43 MB right after a drop) but costs +24 % faults, 4.5 ms twice per world and a call in the menu**; it gains 1.7 s over A at the exit and 25 to 30 MB at the click.
   If the owner wants memory to be gone the moment the menu is back, take `alloc-jemalloc-decay` plus `alloc-jemalloc-purge`; if "back within three seconds" is enough, A alone.
4. Recommendation: **jemalloc with the 3 s decay** (`--features alloc-jemalloc-decay`); keep `alloc-jemalloc-purge` available for a build that must free at once. The default stays glibc until the owner picks.

Not done in MEM9b: a purge after the scene thread has finished loading the first pictures (the renderer's loading path, not the menu's: it would catch the sprite loading's transient, which neither A nor B can); `menu_return` with `--games 2`
(a second world after the return) per variant; more than one run per variant of the exit table; decay values between the three; the window runs after `walk` other than the exit table.

## MEM9c: the shipped default, jemalloc with its default decay and a purge at load and drop (owner, 2026-11-14)

Owner decision: as few page faults as possible in steady play, so **no `dirty_decay_ms` change**; the shipped allocator is plain jemalloc plus the purge, called only when a world is loaded or dropped.
Built: the client's default feature set is `alloc-jemalloc-purge` (`crates/apps/client/Cargo.toml`); any other allocator is chosen with `--no-default-features --features alloc-X` (with none of them: glibc), and
`alloc-jemalloc-decay` and the rest stay as features. **MSVC:** jemalloc does not build there, so the dependency is target-gated and the `jemalloc*` features leave the platform's allocator in place; mimalloc is the
one to turn on by hand for a Windows build (`--no-default-features --features alloc-mimalloc`), but it was not measured on that target. Three purge points, none on a timer or per frame: the menu has dropped a world and made the
Lua world again, the game has started from the loading screen (both `menu/lua_menu.rs`), and **once after the first picture is drawn and its sprites are cut, on the scene thread that owns that loading step**
(`renderer/window/src/scene_thread.rs`, `release_loading_memory`; its time is written to the `--timing` file as the loading step "release free memory after the first picture").

Measured on a snapshot of the tree (built in one go, binaries checked for the call by a marker string). `jemalloc-purge2` is the same tree without the call after the first picture, so the third point can be told apart; 3 runs
per row to `walk`, 2 for the exit; the machine was shared (load 5 to 17).

| | glibc | jemalloc (plain, no purge) | purge at drop and handover (`purge2`) | **default: plus the point after the first picture** |
|---|---|---|---|---|
| purge after the first picture, ms (3 runs) | - | - | - | **0.4 to 0.9** (lands after the first answer is sent, before the second) |
| resident at the click (MB) | 1,036 | 1,051 | 1,028 | 1,003 (peak 1,027) |
| resident 10 s after the click | 1,038 | 1,002 | 1,005 | 1,008 |
| resident `still` / `walk` | 1,080 / 1,095 | 1,038 / 1,071 | 1,039 / 1,075 | 1,044 / 1,060 |
| minor faults over the load (window client, `loading` phase) | 98,000 to 102,000 | 50,800 to 52,700 | 51,200 to 51,700 | 50,200 to 55,200 |
| minor faults in `still` (60 s) | **11,400 to 12,000** | 29,000 to 33,200 | 27,000 to 35,400 | 28,500 to 35,300 |
| minor faults in `walk` (30 s) | 2,700 to 3,400 | 17,200 to 20,000 | 15,800 to 25,500 | 18,700 to 26,900 |
| menu exit: seconds until memory settles; level 20 s later (MB) | (earlier table: 1.0; 1,175) | 7.4 to 8.2; 949 to 1,003 | 1.6 to 1.8; 917 to 959 | 1.5 to 1.6; 966 to 973 |
| window-less solo flow: resident right after a drop (MB), worlds 2 to 5 | 255 to 261 | 240 to 255 | (same code as the default) | **40 to 44** |
| solo flow: minor faults over a world (5 s of play) | 91,400 | 93,100 | | 117,300 (+26 %) |
| solo flow: user / system cpu ms, start to playable ms | 3,810 / 245, 2,207 | 3,545 / 230, 2,034 | | 3,575 / 240, 2,030 |
| solo flow: worst of 3,000 frames after the click (median; one outlier in 20 worlds each) | 4.0 | 3.7 | | 3.8 (outlier 20.7; plain jemalloc 13.6) |
| window client scene-thread answer, mean over a run to `walk` (ms; load 5 to 16) | 15.8, 16.1, 18.9 | 12.9, 16.0, 16.7 | 12.8, 15.6, 14.3 | 14.1, 14.7, 14.7 |

What it says:
- **The purge hitch is under a millisecond** after the first picture (0.4 to 0.9 ms) and 4.5 ms at the drop; it lands after the first picture is sent, so the first picture (the 400 to 460 ms answer, the same in all four builds) is not delayed.
- **The point after the first picture finds almost nothing to return** with jemalloc: by then the resident size is already the plain jemalloc's (1,003 against 1,028 without the call at the click, equal 10 s later, `still` and
  `walk` equal within the spread). The 188 to 230 MB of MEM2c were glibc's free memory; jemalloc keeps far less of it. The call is cheap and harmless, and it stays because the owner asked for it.
- **`still` and `walk` page faults equal plain jemalloc's**: `still` 28,500 to 35,300 against 29,000 to 33,200; `walk` 18,700 to 26,900 against 17,200 to 20,000 (the purge builds' median is higher, 22,000 against 18,500, but
  the ranges overlap with three runs and the build without the third point shows the same spread). Over a whole load the purge adds about 24,000 faults in the window-less run (+26 %, 4 MB pages touched again after
  the drop's purge) and 0 to 4,000 in the window client's load.
- **Finding for the owner: plain jemalloc has 2.5 to 6 times more minor faults than glibc in steady play** (`still` about 30,000 against 11,700, `walk` about 18,000 against 3,000, per run). That is jemalloc's default decay
  returning dirty pages after 10 s and the program touching them again. Each fault is about a microsecond; no frame-time difference showed (above), but if "as few faults as possible in steady play" is the goal, glibc (or
  jemalloc with `dirty_decay_ms:-1`, which never returns pages and keeps the memory) has fewer; jemalloc's gain is the 40 to 100 MB lower resident size, the 10 % faster start and the memory returned after the exit.
- Exit to the menu: plain jemalloc settles in 7.4 to 8.2 s; with the purge points in 1.5 to 1.8 s; the level reached is the same (917 to 1,003 MB, the exit's transient peak is 1,360 to 1,390 in all).

Gates run: `solo_flow` 31 of 31 on the default build (`--test-threads=1`, 6 GB scope), `cargo xtask check-deps`, `check-tree`, `check-silence` ok, `python3 tools/check_tags.py` no problem of D415, main tree `cargo check` with the
default features and with `--no-default-features --features alloc-mimalloc`. Not done: a measurement on an MSVC target; a run of `menu_return` with `--games 2`; the faults of the window client's phases after `walk`.

## MEM9d: fewest minor page faults in steady play, with memory at or below glibc's (owner, 2026-11-15)

Question: plain jemalloc had 2.5 to 6 times glibc's minor faults in `still` and `walk` (its 10 s decay returns pages the program touches again). Which setting has the fewest faults, with the resident size
at or below glibc's and the purge benefit at load and drop? Compared in a snapshot of the tree (all binaries built within minutes of each other, checked for the marker string of the first-picture call, and for
`dirty_decay_ms:-1,muzzy_decay_ms:-1` in the baked build), window client `--stop-after menu_return` 3 runs per row, window-less solo flow 5 rounds x 5 worlds; load average 4 to 20 (the machine was shared; the faults and the
memory are not load-sensitive, the answer times are). `jemalloc nodecay` is the compiled-in `dirty_decay_ms:-1,muzzy_decay_ms:-1` (a variant with `muzzy_decay_ms:0` is the same inside the spread); every jemalloc row keeps the
three purge points. Minor faults are counted per phase from `/proc/PID/stat` (`mem_probe.py`).

| Variant | resident at the click | `still` | `walk` | faults: loading | faults: `still` (60 s) | faults: `walk` (30 s) | exit settles in s; level 20 s later | answer mean / p95 ms |
|---|---|---|---|---|---|---|---|---|
| glibc | 1,076 | 1,128 | 1,131 | 97,400 | **11,500** (11,100 to 12,300) | **4,100** (3,800 to 5,100) | 1.7 to 2.4; 1,188 to 1,263 | 14.0 to 15.6 / 26.7 to 29.8 |
| glibc-tuned (`mallopt` 2 arenas, 128 KiB) | 945 | 987 | 1,004 | 172,800 | **781,000** (676,000 to 963,000) | **699,000** (671,000 to 1,029,000) | 1.6 to 2.1; 1,021 to 1,075 | 15.2 to 21.1 / 27.7 to 38.1 |
| glibc-tuned and the trim points | 929 | 992 | 1,012 | 172,300 | 871,000 | 971,000 | 1.7 to 6.3; 863 to 967 | 15.3 to 24.1 / 28.7 to 45.9 |
| jemalloc default decay and the purge (MEM9c) | 989 | 1,039 | 1,073 | 53,600 | 32,000 (30,700 to 33,300) | 20,200 (18,700 to 22,900) | 1.6 to 2.2; 948 to 961 | 14.4 to 18.3 / 24.8 to 33.0 |
| jemalloc `muzzy -1`, dirty `-1`, and the purge | 995 | 1,045 | 1,081 | 38,200 | **12,600** (12,100 to 12,900) | 10,200 (9,300 to 10,200) | 1.6 to 1.9; 1,009 to 1,019 | 13.6 to 15.3 / 25.5 to 27.8 |
| jemalloc dirty `-1`, muzzy `0`, and the purge | 993 | 1,061 | 1,074 | 39,700 | 13,300 (12,200 to 13,400) | 8,700 (8,100 to 9,200) | 1.6 to 1.7; 1,006 to 1,014 | 13.4 to 19.4 / 25.8 to 36.6 |

A second snapshot (later tree, same method) checks the baked default and repeats the comparison with glibc, because the tree's own changes moved every row (glibc `still` 18,300 here): glibc **18,300** `still` and 3,100 `walk`,
97,100 over loading, `still` 1,140, exit level 1,121 to 1,213; the baked `alloc-jemalloc-nodecay` + `alloc-jemalloc-purge` build (5 runs) **19,300** (14,200 to 19,600) `still`, 9,200 `walk`, 40,000 over loading, `still` 1,052 (1,006 to 1,077), exit
level 911 to 1,018, settles in 1.6 to 2.2 s; the same configuration by environment on the purge build 18,700, 11,400 and 44,000, `still` 1,006: the compiled-in setting does what the environment one does.

Window-less solo flow, 5 rounds, worlds 2 to 5 (median, range): resident right after a drop (the purge frees it **with decay off too**): glibc 267 MB, jemalloc default decay 43, jemalloc no decay **36 to 40** (the purge ignores
decay); in a world 664 (glibc), 523 (jemalloc, any decay setting); user cpu 4,260 (glibc), 4,115 (default decay), 3,770 to 3,850 (no decay) ms, system cpu 270 to 290 ms for all; start to playable 2,415 (glibc), 2,351 (default decay),
2,222 to 2,233 (no decay) ms; purge call 4.1 to 8.8 ms; worst of 3,000 frames after the click 4.7 to 5.7 ms (median) with one outlier in 20 worlds each.

What it says:
- **glibc-tuned is out**: with a trim threshold set the C library stops growing its mmap threshold, so every frame's big buffers are mapped and unmapped again: 70 to 170 times glibc's faults in `still` and `walk` and slower answers (15 to 24 ms
  mean). The 11 % memory win of MEM9 came from that churn; the trim points do not repair it.
- **jemalloc with no decay matches glibc's faults in `still`** (12,600 against 11,500 in the first snapshot, 19,300 against 18,300 in the second: +5 to +10 %), has 2.5 times fewer faults than jemalloc's default decay
  (32,000), and 2.5 times fewer than glibc over a load (38,000 to 40,000 against 97,000). **It does not match glibc in `walk`**: 8,700 to 10,200 against 4,100 (3,100): walking over fresh chunks asks for new pages that jemalloc has to fault in
  where glibc reuses the heap it kept; that is 2 times fewer than the default decay's 20,200, but still 2.5 to 3 times glibc. Over `still` plus `walk` (90 s) the totals are glibc 15,600 / 21,400 and no decay 22,800 / 28,500.
- Memory: 83 to 130 MB **under** glibc's at `still` and `walk` (1,045 against 1,128; 1,052 against 1,140), 170 to 240 MB under it after the exit; at the click 995 against 1,076. The exit still settles in 1.6 to 2.2 s (the purge), no worse than the
  default decay's.
- Speed: unchanged or better: start to playable 8 to 10 % faster than glibc and 5 % faster than the default decay; answer times are inside the noise (13.6 to 15.3 ms mean against glibc's 14.0 to 15.6); no GC-like behaviour (no timer, no
  per-frame purge; the three purge calls are 4 to 9 ms each at the load and drop moments).

**Recommendation and what changed:** jemalloc with no decay and the three purge points is the client's default now (`default = ["alloc-jemalloc-nodecay", "alloc-jemalloc-purge"]`; Unix; MSVC unchanged). No jemalloc setting matches glibc's
faults in `walk` (2.5 to 3 times). The options if `walk` faults matter most: plain glibc (fewest faults everywhere, resident 80 to 130 MB higher, no memory back at the drop: `--no-default-features`), or glibc with the trim points
(`alloc-glibc-trim`; one window run, first snapshot, whose probe ended with exit status 1 after all phases, cause not investigated: click 991, `still` 982, `walk` 1,027 MB, exit level 1,054; faults 100,500 over loading, 14,900 in `still` (+30 % on glibc),
11,300 in `walk` (2.8 times glibc, like jemalloc's 10,200); answer mean 17.3 ms at an unknown load). That is lower in memory than jemalloc but has jemalloc's `walk` faults, 2.6 times its loading faults and no speed gain, so it does not beat the default.
