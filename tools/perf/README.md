# Memory tools (MEM1)

Role: harness author. One command measures the window client's memory through a whole session; the rest of the page says what it samples, the limits that
bind every run, and how to read the output. Budgets and measured rows are in [docs/performance/memory.md](../../docs/performance/memory.md).

```
python3 tools/perf/mem_probe.py run [--out DIR] [--games 2] [--stop-after PHASE] [--checkpoints none|gc|all]
python3 tools/perf/mem_probe.py report DIR
python3 tools/perf/peak_rss.py -- COMMAND ARGS...           # peak resident memory of a window-less command (offscreen example, test), capped
python3 tools/perf/allocator_compare.py build|micro|solo|menu|report   # the allocator comparison of MEM9 (docs/performance/allocators.md): one client, test binary and micro benchmark per allocator, runs capped and interleaved
```

## Limits that bind every run (owner rule, 2026-11-14)

A run without limits once took the machine down. `mem_probe.py` cannot be run without them and `peak_rss.py` neither:

- the probe re-runs itself in a cgroup scope (`systemd-run --user --scope`, `MemoryMax=4G`, `MemorySwapMax=0`), the client runs in a second scope (`MemoryMax=3072M`, `MemoryHigh=2560M`, no swap;
  `--cap-mb` lowers it, never raises it), so a cap hit kills only that scope; without `systemd-run` the probe refuses to start;
- a watchdog in the probe reads the client's `VmRSS` every 100 ms and kills its process group at 2500 MB resident, at a growth of 500 MB in one second once above 1500 MB
  (below that the client's own start-up grows 540 MB in a second), and when the machine has under 4 GB available; the run ends with the phase name and the numbers
  (`--no-growth-rule` drops the growth rule only);
- scratch files are on the disk under `.local/mem/scratch/` (`/tmp` is memory), the client lock `.local/client.lock` is held, one run at a time, the client has a private
  Xvfb and `-nosound` (the helpers of `tools/parity/client_window/run_client.py`), never Steam, never `~/Zomboid`;
- a run writes under 5 MB, except `--heaptrack` (a raw file of 50 to 120 MB, deleted after its analysis) and `--malloc-watch` (60 KB).

Because of the 2500 MB watchdog a session that needs more than that is cut at the phase that passes it; the table says which phase and the numbers at the kill.

## What a run records

Phases, in order (`--stop-after NAME` ends the run there): `launch` (process start to the menu), `menu_idle` (30 s), `loading` (Play to the click that ends the loading
screen), `world_settle` (10 s), `still` (60 s), `walk` (30 s), `run` (30 s, Left Shift), `sprint` (45 s, Left Alt), `zoom` (wheel, 20 s), `still_after` (20 s),
`menu_return` (exit to the menu, 20 s; `--games 2` plays a second world and returns again, which shows what a world leaves behind). Walking is legs of a growing
square so the chunks are fresh. The driver Lua is `tests/oracle/ui/mem_probe_driver.lua` (public API only: plays the creation screens, logs the Lua heap, answers `gc` and `census`).

| File | Content |
|---|---|
| `samples.csv` | every 100 ms: `foot` (resident plus swap), `rss`, `hwm`, `anon`, `file`, `shmem`, `swap`, threads; the proportional set every 500 ms |
| `gpu.csv` | every second: video memory of the client process (nvidia-smi, or the drm fdinfo counters on AMD and Intel) and of the whole GPU |
| `lua_heap_t.csv` | the Lua VM's heap in MB about every second, without a collection |
| `phases.json`, `result.json`, `report.md` | per phase: start, peak, end, growth per 10 s, resident, swap, anon, file, Lua heap before and after a full collection, Lua tables |
| `peaks.json` | the biggest mappings (by file and the largest anonymous maps) at every new high of 80 MB, at the kill, and at each phase end |
| `malloc.csv` (`--malloc-watch`) | the C allocator's arena, mapped, in-use and free kB ten times a second (`mallocwatch.c`, an LD_PRELOAD library built into `.local/mem/`) |
| `heaptrack.txt` (`--heaptrack`) | the allocation sites at the peak (heaptrack; slow, pair with `--stop-after`) |
| `gpu_report.jsonl` (`--gpu-report`) | the renderer's own video memory report: bytes in use and reserved, the biggest groups by label (D360, `PZR_GPU_REPORT`) |

`--gdb-at-mb N` runs the client under gdb as the probe's child and stops it when it passes N MB resident, writing every thread's backtrace to `client.log`: who is
allocating in a climb. `--preload LIB` and `--env K=V` set what-ifs (another allocator, `MALLOC_ARENA_MAX`).

## Reading it

The resident set is not the footprint on a loaded machine: the kernel swaps cold pages out (the menu's 1 GB "drops to 160 MB" within 30 s on a machine under memory
pressure while the program still holds it), so every table counts `foot` = resident plus swap. Under the no-swap cap there is no such drop. The Lua heap and the C
allocator's counts say what the resident set is made of: resident = C heap in use + free + mapped + the Lua heap (its own allocator, not the C library's) + library
and file pages + driver and shared pages.

## Window-less: the Lua boot and a started world (MEM4)

The client's Lua boot and the world's data can be measured without the client, its window or its lock: the allocator counters of `mallocwatch.c` over a window-less program,
and a jemalloc heap profile for who holds what. Build the library as for `--malloc-watch` (the probe puts it in `.local/mem/libmallocwatch.so`).

```
# Lua boot to the main menu (the probe of the harness ui_boot_main_menu), C heap in use and free ten times a second
PZR_MEMPROBE_MATCH=ui_boot_probe PZR_MEMPROBE_MALLOC=OUT/malloc.csv \
  python3 tools/perf/peak_rss.py -- env LD_PRELOAD=.local/mem/libmallocwatch.so PZR_MEMPROBE_MATCH=ui_boot_probe PZR_MEMPROBE_MALLOC=OUT/malloc.csv \
  crates/target/release/examples/ui_boot_probe --out OUT/boot.jsonl --frames 6000
# who holds it: a profile every 4 MB allocated (the last file is near the end of the boot); read with jeprof --text --cum --inuse_space BINARY FILE
python3 tools/perf/peak_rss.py -- env LD_PRELOAD=/usr/lib/libjemalloc.so.2 MALLOC_CONF=prof:true,prof_active:true,lg_prof_sample:15,lg_prof_interval:22,prof_prefix:OUT/jeprof \
  crates/target/release/examples/ui_boot_probe --out OUT/boot.jsonl
```

The watched process is matched by the first 15 characters of its name (`/proc/self/comm`), so a test binary needs its full short name (`PZR_MEMPROBE_MATCH=solo_flow-a4f65`). A started world (the creation screens, the build, the loading screen's click, no renderer)
is a `Session::start_the_game()` of `crates/apps/client/tests/solo_flow.rs` held alive for a few seconds in a scratch test; `prof_final:true` with a `process::exit` while the session is alive gives the profile of the whole world.
The output of the probe is also the equality check of a memory change: the same rows before and after (`cmp` of two `boot.jsonl`).
Use `-j 3` for a build or test of the Lua crates inside a 6 GB scope: a wider build was killed by the cap.
