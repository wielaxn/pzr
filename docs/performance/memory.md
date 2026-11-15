# Memory: budgets, measured rows and who holds what

Role: harness author (queue task MEM1, steps 1 and 2: measure and attribute). Measured 2026-11-14 on the development machine (Ryzen 9 9950X3D, 60 GB, RTX 5080, Nvidia driver 615.71),
release client of the working tree of that day (built 06:01 and 06:37, with other agents' uncommitted changes in it), private Xvfb, `-nosound`, scratch cache.
Rule of this page ([parity-cost](parity-cost.md)): measured rows and their source only; the budgets are the owner's, the draft rows beside them are the lead's to confirm.
Tool and limits: `tools/perf/mem_probe.py` ([README](../../tools/perf/README.md)); one command, under a memory cap with no swap and a watchdog.

```
python3 tools/perf/mem_probe.py run [--stop-after menu_idle|loading|still|walk|run|sprint] [--games 2] [--gpu-report] [--malloc-watch]
python3 tools/perf/mem_probe.py run --stop-after menu_idle --preload /usr/lib/libjemalloc.so.2 \
    --env "MALLOC_CONF=prof:true,prof_active:true,lg_prof_sample:17,lg_prof_interval:28,prof_prefix:OUTDIR/jeprof"   # then: jeprof --text --inuse_space BINARY OUTDIR/jeprof.*.heap
python3 tools/perf/peak_rss.py -- crates/target/release/examples/vanilla_offscreen ...                              # peak of a window-less command
```

## Owner rules for every memory change (2026-11-13 and 2026-11-14)

- The look and the logic of the game never change: a fix is a change of representation (format, sharing, lifetime, pooling) that leaves every picture and every simulation row equal,
  proven by the render, `ui_*` and matrix gates. A change that alters logic is allowed only if it truly improves the logic, then it is not faithful and sits behind its own
  off-in-faithful optimization switch with a registry row; such tasks are marked below. The two extra canvas layers of the body ghost and the 0.5 faint-sprite cut stay unless removable with no appearance difference.
- Budgets: under 1 GB in nearly every scenario, system memory and video memory counted separately and each reported against it (the owner may set another video budget);
  a very populated scene (1,000 zombies or more) at most 3 GB resident plus video on a decent computer (6 cores, 16 GB, mid-range discrete GPU: 60 fps average, 1 percent lows over 30 fps);
  modded: memory up to 3x the base budget (ceiling), under 1.5x the target, frame time within 1.5x of the unmodded.

## Budget table (draft; today's measured value beside each row)

System memory = the client process's resident set plus anything swapped out; video memory = the renderer's allocator report plus the driver's context (the probe prints both).

| Scenario | System budget | Measured today (system) | Video budget | Measured today (video) | Gate |
|---|---|---|---|---|---|
| Launch peak (start to the menu drawn) | 1 GB, with a cap on the peak | **981 to 1,017 MB** at 2.2 to 3.6 s; **685 MB after MEM3**, **496 MB after MEM4 and MEM5** | one device: 256 MB reserved | 215 MB (driver context, nvidia-smi); allocator in use 1 MB, highest 35 MB, 256 MB reserved | `mem_probe run --stop-after menu_idle`, peak column |
| Menu idle (after the title sequence) | 100 MB (the owner's figure; stretch) | **1,008 to 1,016 MB** and flat for 30 s; **681 MB after MEM3**, **484 MB after MEM4 and MEM5** (30 s, +11 MB per 10 s) | as above | as above | same, end column and growth |
| World loaded, standing still, 60 s | 1 GB, lower later | **1,035 MB** after MEM2 to MEM5 (1,413 MB after MEM2 and MEM3) (2026-11-14, flat: +2.3 MB per 10 s); before: at least 2,620 MB (the watchdog stopped five runs at the world's first second) | 1 GB (draft) | not measured (needs the world) | `--stop-after still` once the world fits |
| Walking, running, sprinting over fresh chunks | still plus bounded growth per chunk window | not measurable (as above) | same | not measured | `--stop-after sprint`, growth per 10 s |
| Zoom change | no step above 50 MB | not measurable | no step above 100 MB | not measured | `zoom` phase |
| Back to the menu, second world | second world within 5 percent of the first | not measurable | same | not measured | `--games 2` |
| 1,000 zombies, decent computer | 3 GB system plus video | not built (zombies are not drawn yet) | in the 3 GB | not built | later probe with the frame-time gate |
| Modded sets (Workshop corpus) | under 1.5x (target), 3x (ceiling) of the same scenario unmodded | not run | same | not run | the probe with the set loaded, boot and after 60 s |

## Measured: the menu (30 s, no swap, three runs agree within 40 MB)

| Fact | Value |
|---|---|
| Start to peak | 0 to 0.1 s: 106 MB; 2.2 s: 780 to 980 MB; peak 981 to 1,017 MB at 3.6 s (the climb is two steps: the Lua boot to about 330 MB, then 420 MB in half a second) |
| Menu idle, 30 s | 1,008 to 1,016 MB at the end, growth +9 to +14 MB per 10 s (the Lua heap grows by about 10 MB and the rest is the title sequence's textures) |
| Made of (resident 1,008): | anonymous 900, files and libraries 85, shared 24 |
| C allocator at the menu | 754 MB taken from the system, 728 MB in use, 26 MB free, 39 MB in separate maps (`--malloc-watch`); jemalloc in its place: 1,083 MB resident, the same, so this is live data and not fragmentation |
| Lua VM heap (its own allocator, not the C library's) | 93 to 109 MB counted without a collection, **51 MB after a full collection**; 48,278 tables, 442,745 keys, 3,087 globals reachable from the globals |
| Video | driver context 215 MB (constant from the menu through loading; nvidia-smi per process); the renderer's own allocator report: 1 MB in use at the end, highest 35 MB, 256 MB block reserved (D360, `--gpu-report`) |

**The owner's "drops to about 90 MB after the thunder" does not happen here.** On a machine with free memory the resident set stays at about 1 GB for as long as the menu runs
(the program touches those pages only once). On a machine that is short of memory the kernel swaps the cold pages out and the resident set falls to 160 MB within 30 s while the
program still holds them (seen on the loaded development machine before the caps: resident 980 to 160 MB, swap 0 to 794 MB, the C allocator's in-use count unchanged at 728 MB).
So the fall is the operating system's, not the program's: the footprint (resident plus swap) is the figure every table here uses. What the owner saw on his machine (Windows,
working set) is probably the same effect; the question to him is in the queue.

## Measured: who holds the menu's memory

The C heap at the end of 30 s idle, by allocation site (jemalloc heap profile, 784 MB in use; symbols from the binary):

| Holder | MB | Share | Note |
|---|---|---|---|
| **FMOD: sound bank data** (`System::createSound` on the install's banks, even with `-nosound`) | **378** | 48 % | the install's banks are 1,454 MB on disk (ZomboidSound 735, ZomboidMusic 669, MP 40, radio 9); loaded at start-up, never used in the menu |
| Lua host boot of the client role (`boot_client`) | 272 | 35 % | of it: item and recipe scripts 73, tile definitions 62, `read_module` 69, the Lua class table 39 (1,044 classes: 22 registered, 19 built), hash tables 42, script text and others |
| Menu and interface painter (`run_menu`) | 41 | 5 % | |
| Nvidia driver host memory (device, compiler) | 29 + 21 | 6 % | |
| Other | about 20 | | |

Outside the C heap: the Lua VM 93 to 109 MB (51 MB of it live after a full collection; the rest is garbage waiting for the collector), files and libraries 85 MB, shared 24 MB. The Lua side
is therefore about **10 percent** of the menu's resident memory (about 105 MB counted, 51 MB live) plus its share of the C heap (the class table 39 MB, the scripts and tile tables the Lua host reads 135 MB): Lua and the data
it needs are about a quarter; **FMOD's banks alone are about 40 percent.** The owner's suspicion of Lua is partly right (a quarter) but the biggest single holder is the audio banks.

## Measured: the world's first second (the loading blow-up)

After the click that ends the loading screen the footprint goes 1,309 MB (loaded world, before the first picture) to 1,883, 2,490 and 2,644 MB in 0.3 s, about 3 GB a second. Five runs
(glibc and jemalloc, with and without heaptrack, with a frame cap) were stopped by the 2,500 MB watchdog in that second (2,618 to 2,652 MB at the kill); the same climb with no cap, on a machine that was already
short of memory, is the probable start of the run that took the machine down. What the heap holds at the kill (jemalloc profile, 2,108 MB live in the C heap, the climb still going):

| Holder | MB | Share | What it is |
|---|---|---|---|
| decoded sprite pixels (`sub_texture_pixels`: each page decoded and every sprite cut out into its own pixel copy) | **636** | 30 % | grows while pages decode; the world's tile packs decode to 2,037 MB in all (Tiles2x 1,491; JumboTreesBigs 339; the rest 207) |
| the tile packs' page images as read from the install (`read_texture_pack`: the file is read (284 MB for Tiles2x) and every page's PNG copied out of it) | **391** | 19 % | held for the whole run; the read buffer is a second 284 MB while a pack is parsed |
| FMOD banks | 380 | 18 % | as at the menu |
| Lua host boot and the world's data | 266 + 125 + 63 | 22 % | `boot_client`, tile definitions, map cell headers |
| depth pictures (`decode_depth_map`) | 62 | 3 % | |
| vector growth and hash tables | 92 + 84 | 8 % | |

Window-less, the renderer alone (offscreen example, one frame, 1280x720, the same packs and sprite library): peak **1,498 MB** for the camera scene `r_cam` (541 sprites) and **2,033 MB** for the
atlas scan's view (1,893 draws), which is what a world's first picture costs on top of the menu's 1 GB; a second frame maker in the same process adds 225 MB and four add 283 MB in all, so the
renderer frees most of what a frame maker holds. The in-game total is therefore the menu's 1.0 GB plus the world's data (about 0.3 GB, measured at the click) plus 1.5 to 2 GB of sprite loading:
**3 to 3.5 GB at the world's first picture** by these parts, against the owner's report of about 300 MB standing still. The probe cannot follow the world beyond 2.5 GB (below).

The runaway of the first full run: its allocator counters show the C heap flat at 1,008 MB from 130 s to the end at 160.9 s, so the growth that stopped the machine was not in the C heap. The
probe's driver then ran a census of every table reachable from the globals with no bound on one table's keys, in a world whose emulated Java objects can make entries as they are walked, in the
VM's own allocator, which the C counters do not see. That is the probable cause and it is the probe's own: the census is bounded now (tables, keys, keys of one table; it names the table that overflows) and runs
only in the menu by default; in a world it is opt-in (`--checkpoints all`). It could not be tested in a world under the caps, because the world alone passes 2.5 GB. The engine's own climb in the world's first second is real and bounded by the packs (3 to 3.5 GB by the parts above).

## Measured: the audio banks after MEM3 (2026-11-14)

Same probe, same machine, release client built from the same working tree with and without the change, `menu_idle` (`--stop-after menu_idle --gpu-report`):

| | Peak MB | End MB | Anonymous end | Files and libraries end | C heap in use (jemalloc profile) | FMOD in the C heap |
|---|---|---|---|---|---|---|
| before (loaded from the files) | 995 | 992 | 883 | 85 | 776 MB | 381 MB |
| after (mapped, in place) | 685 | 681 | 547 | 111 | 432 MB | 30 MB |

The 380 MB were FMOD's copies of the samples the game asks for at start (all 4,620 events, asked in the background as the stock does); the call is still made for every event. With the bank
mapped, FMOD uses the sample bytes where they lie in the file, so only the banks' metadata is left in the heap (30 MB). The mapped file pages that are touched (the music event's start, the metadata) show as
26 MB more file-backed resident memory (ZomboidSound.bank 20 MB, ZomboidMusic.bank 5 MB), memory the system can drop. Because the same path serves every mode, `-nosound` holds the same 681 MB; it does
not skip anything (the call trace of the harness has the same calls), it no longer copies. Video memory is unchanged (215 MB).

## Phases the probe could not measure

Standing still, walking, running, sprinting, zoom, the way back to the menu and a second world need a world below 2.5 GB. `--stop-after` and the checkpoints are in place; the first fix task
below brings the world under the cap. Until then the movement growth (the owner's "more while moving") is unmeasured, and so is the chunk window's share, the scene thread's copies and the video memory of a world (the 8192 by 8192 atlas, 335 MB with its depth picture, and the canvases).

## Ranked fix tasks (each a change of representation; gate: the probe's phase row, and the render, `ui_*` and matrix gates equal)

| Task | What | Expected saving | Gate |
|---|---|---|---|
| **MEM2** (top; done 2026-11-14 except the CPU pixels of a drawn sprite, see "MEM2 result") | World start: keep each page's image as a range of its pack file and read it when the page is decoded (no read buffer, no copy held); decode a page only when sprites of it are asked for and cut just those out as the rows are decoded; read a depth picture only as far as the cells asked for; at most 8 pages in flight | **1.0 to 1.9 GB** at the world's first picture and 300 to 390 MB held | `--stop-after world_settle` under 1.6 GB, then `still` under 1.2 GB (needs MEM3 and MEM4 on top); every render similarity gate pixel-equal; `body_on_the_real_map`, `canvas_probe`, `moving_exact` equal |
| **MEM3 (done 2026-11-14)** | Audio banks: every bank file is loaded through a read-only memory map and FMOD points the sample data into the mapping (its in-place memory load), in every audio mode, so the samples the game asks for at start (all 4,620 events, as the stock does) are not copied into the heap; the pages are the file's and cost memory only when a sound plays. A file that cannot be mapped is loaded the plain way. D380 | **311 MB** at the menu (992 to 681 MB, FMOD's heap 380 to 30 MB; 344 MB less C heap, 26 MB of bank pages resident) | `menu_idle` 681 MB (under 700); `audio_trace` `ui_menu_click` and `title_lightning` PASS, our two call sequences before and after equal call for call; `audio_banks` PASS |
| **MEM4 (done 2026-11-14)** | Lua host boot and world start data in compact form: an item keeps the values of the keys it set (sparse list, not 372 cells), no definition texts after the script version, one shared item catalog, the item environment keeps only the tile sprites moveable items name, sprites share equal property and flag sets, the cell headers share tile names. D420 to D424, D427, D428 | **379 MB** at `still` (1,414 to 1,035 MB; 213 MB at the menu, 249 MB of C heap in the window-less world) | `menu_idle` and `still` rows; every Lua probe equal (see "MEM4 and MEM5 result") |
| **MEM5 (done 2026-11-14)** | One full collection when a Lua boot ends (client, server) and when the loading screen hands over to the game. D423. The incremental collector lets the heap grow back to 95 to 110 MB within 30 to 60 s, so the phase ends show no sustained saving; a lower collector pause is the follow-up (MEM5b) | the VM's counted heap right after the boot 94 to 118 MB to 51 to 64 MB; no change at the phase ends | `menu_idle` Lua column; all Lua probes equal |
| **MEM6 (done 2026-11-14)** | A world left memory behind in one process: the solo flow test hit an 8 GB cap in its twelfth world (about 550 MB a world, 480 MB of it live by the jemalloc count). Cause: a Lua host that is dropped was never closed (a function the VM holds keeps state that holds a value of the VM, so the VM, its class table and everything its functions captured, the item and recipe scripts, the tile definitions, stayed for the process; every game exit and `ResetLua` made one more). Fix: `Lua::close`, called by the host when it is dropped | **about 550 MB a world, now flat** (jemalloc: 61, 64, 60, 59 MB after worlds 1 to 4 dropped; glibc plateaus after the second world) | `solo_flow::worlds_dropped_one_after_another_end_flat` (5 worlds, last within 150 MB of the second); `pz-lua` `tests/close.rs`; the whole `solo_flow` binary (30 tests) now passes in one process under 6 GB |
| MEM7 | Video memory by label once a world fits: the atlas (8192 squared with depth 335 MB, 4096 squared 84 MB by `--canvas-memory reduced`), the canvases and their layers, the UI painter; keep the body ghost's two layers (about 16 MB at 1080p) | to measure | `--gpu-report` table of a world; each label has a size matching the textures it names |
| MEM8 | After MEM2: measure standing, walking, running, sprinting, zoom and the second world with the probe, then add the chunk window's cap and pooling by what the numbers show; later the 1,000-zombie probe and the modded sets (the probe takes `--client-arg` and an install with the set) | to measure | the budget table above |

None of MEM2 to MEM8 may change a picture or a simulation row; a task that would (for example dropping a cache that changes what the player sees) is marked an extra behind its own switch.

## MEM2 result (implementer, 2026-11-14)

Same machine and method as above, release client, `mem_probe.py run --stop-after still`, no swap, glibc allocator, tree of that day without any audio change (the audio banks are MEM3's). The first figure of each pair is what the previous build did at the same step.

| Fact | Before | After |
|---|---|---|
| World's first second (probe watchdog) | killed at 2,618 to 2,652 MB, still climbing (five runs) | **1,733 MB**, no kill; settles flat |
| `world_settle` end | not reachable | **1,733 MB** (gate 1.6 GB: 130 MB over) |
| `still` end (60 s), growth per 10 s | not reachable | **1,741 MB**, +1.9 MB per 10 s |
| Sprite pixels held at the world's first picture (heap profile, in use) | 636 MB and growing (2,037 MB if every page is touched) | **96 MB** (the sprites that are drawn) plus 15 MB of their depth levels |
| Page images held (read buffer 284 MB, copies 391 MB) | 391 MB held, 675 MB at the peak while a pack is parsed | 0 (read from the pack file one page at a time, about 1 MB of PNG at once per decode thread) |
| Depth pictures | 242 MB and growing (757 MB if every tileset is touched: one byte a pixel, decoded whole) | 15 MB (each sprite's own levels) |
| Window-less renderer, camera scene `r_cam` (17 shots), peak resident | 1,842 MB | **1,036 MB** |
| Window-less renderer, the 276 shots of `render_scene` in one process, peak resident | 3,469 MB | 2,117 MB |
| Pictures | | all 276 byte for byte equal (see below) |

**With MEM3 in the same tree** (the audio banks mapped in place, D380; `mem_probe.py run --stop-after still --malloc-watch`, working tree of the same day, no swap): menu_idle end **680 MB**, loading end 1,400 MB, `world_settle` end **1,403 MB (gate 1.6 GB met)**, `still` end **1,413 MB** (+2.3 MB per 10 s; gate 1.2 GB not met, 213 MB over), video 985 MB. C allocator at the end: 754 MB in use, 188 MB free but not returned, 64 MB in separate maps.

What is left of the 1,733 MB at `world_settle` (the build without MEM3; subtract about 310 MB for the combined build): the menu's 988 MB (FMOD banks 370 = MEM3, the Lua host boot 280 = MEM4, the Lua VM 110 and the rest) plus 745 MB of the world: the world's own data (map headers, tile definitions, about 200 MB in use), the sprites 111 MB, the C allocator's free but unreturned memory (230 MB after the first picture, glibc; the first picture's frame work and the world's loading leave it, not the sprite loading: with 986 sprites loaded the resident set rises 55 MB, the jump comes from other frame work), and the video driver's mirror of the 985 MB of video memory (shared 66 MB, mapped files 72 MB). **So the two gates are not reachable by MEM2 alone**: with MEM3 added `world_settle` meets 1.6 GB (1,403 MB); `still` at 1.2 GB needs 213 MB more: MEM4 (100 to 150 MB), the allocator's 188 MB of free memory (MEM2c) or the sprites' CPU pixels (MEM2b, 111 MB).

Not done in MEM2: **dropping the CPU pixels of a sprite once it is in the atlas.** The renderer's persistent atlas takes each new sprite's pixels as an upload and holds no CPU copy of the atlas, but the sprite library keeps every drawn sprite's pixels (111 MB here, 55 MB in the 986-sprite camera scene) because the CPU still reads them after the upload: the furniture order tests of a sprite's alpha every frame, the cut-away and repaint make new sprites from them, the character pictures read them, and a full atlas starts over and uploads again. Dropping them needs a way to cut a sprite out of its page again on demand (about 5 ms a page). It is a change of the sprite type's contract, so it is queued as MEM2b with the 111 MB (and its growth while moving) as the prize.

## MEM4 and MEM5 result (implementer, 2026-11-14)

Same machine and method as above (release client, `mem_probe.py run --stop-after still --malloc-watch`, no swap, 2.5 GB watchdog untouched, glibc). Before: the tree of that morning (MEM2 and MEM3 in, 1,414 MB at `still`); after: the same tree with the changes below. Both builds in the same working tree of other agents' uncommitted work, so the differences are these changes only.

| Phase | Before (end MB) | After (end MB) | Change |
|---|---|---|---|
| `menu_idle` (30 s) | 697 (peak 697) | **484** (peak 496) | -213 |
| `loading` end | 1,402 | 1,022 | -380 |
| `world_settle` end | 1,404 | **1,025** | -379 |
| `still` end (60 s), growth per 10 s | 1,414, +2.3 | **1,035**, +2.3 | **-379 (gate 1.2 GB met, 165 MB under)** |
| Video, driver context | 985 | 985 | unchanged |
| C heap in use at `still` (`--malloc-watch`) | 754 | 535 (110 MB more free but not returned) | -219 |

What changed (all representation, nothing a picture or the Lua can see; rows D420 to D424, D427, D428):

| Holder (jemalloc heap profile, window-less client boot and world) | Before MB | After MB | How |
|---|---|---|---|
| Item scripts (`load_item_world`, boot) | 68 read plus a second copy made by `use_catalog` (the clone shows as `boot_client` itself, 65) | 10 for both | the values of an item are a list of the keys it set, sorted by key (D428: 372 cells of 32 bytes each, 11.9 KB an item, was the 61 MB); the catalog is shared by the client's item book and the item environment (D421); no definition texts after the script version (D420) |
| Tile table kept by the item environment (`load_sprite_table`, boot) | 63 | 0 (built, a few hundred sprites kept) | the weight of a moveable item reads one sprite its script names, so the environment keeps only those (D422) |
| Tile table of the world job (`read_file_tilesets`, kept for the Lua's sprite definitions; the world takes a copy) | 63 for the table, and a full copy of it for the world | 41 for the table (hash map 24, sets and names the rest); the copy shares the sets | sprites with equal properties or equal flags share one copy: 60,781 sprites, 8,212 distinct property sets, 351 distinct flag sets (D424) |
| Map cell headers (`read_cell_header`, world) | 68 | 9 | the cells share one copy of each tile name, and the lists have room for no more than they hold (D427) |
| Lua class table (`install_extended`) | 38 | 37 | not changed |
| Lua VM heap | 94 to 118 counted, 51 to 64 live | 51 to 64 right after a boot, 95 to 110 once the menu or the game has run | one full collection when a boot ends and when the loading screen hands over to the game (D423, MEM5) |

Window-less numbers (no client lock, no window): the client's Lua boot to the main menu (`ui_boot_probe`, the allocator's counters through `tools/perf/mallocwatch.c`, 10 samples a second): peak resident 387 to 205 MB, C heap in use after the boot 276 to 109 MB; a started world alive (`solo_flow` test with the loading click played, no renderer): in use 497 to 248 MB, kept free 146 to 142 MB, separate maps 51 to 0.

Equality: the item probe sets `inventory`, `creation`, `snapshot`, `actions` and, with table addresses and paths left out, `hooks`, the boot probe (`ui_boot_probe`, 4,188 rows: files, events, globals, names, tree), `ui_tree_probe`, `ui_options_probe` and `ui_input_probe` write byte-equal outputs before and after (the stock-format rows `check_s1.py` reads). Tests (private copy, `-j 3`): `pz-data-items` 117, `pz-data-tiles` 40, `pz-data-maps` 78, `pz-items` 154 and its probes, `pz-world` 180 and all its test binaries (feature `testing`), `pz-lua`, `pz-lua-api`, `pz-lua-classes`, `pz-client` (see the roadmap entry for the list and the known failure).

**MEM5 in numbers.** The collection works (it takes 64 ms on the 118 MB heap of the loading screen's end, one frame at the click that the first picture's second or more hides): the VM's counted heap right after a boot is 51 to 64 MB (was 94 to 118). It does not last: the title sequence and the menu's frames make garbage again, and the incremental collector (pause 200 percent) lets the heap reach about twice its live size, so the phase ends read 95.6 MB (menu) and 109.3 MB (still), as before (94.0 and 111.2). The resident set does not show the collection either (the freed blocks stay in the allocator and are reused). A saving that lasts needs a lower collector pause: heap between 51 and about 77 MB at a pause of 150 percent, 20 to 25 MB on average, at the cost of more collector work per frame. That is a tuning, not a representation, and wants a frame-time measurement first: queue MEM5b.

**What is left.** The final heap profile of the window-less world (226 MB in use by the profiler's sample, the Lua VM's own heap not in it): the Lua class table 37 MB (`install_extended`: 1,044 classes, each a table of copies of its methods, and a stand-in for each name of the API list that has no code yet), the tile table's hash map and sprites 41 MB (`read_file_tilesets`; the bucket tables of the two 60,781-sprite hash maps are two thirds empty), text book, fonts and definitions 22 MB (`read_install`), item scripts 10 MB, map cell headers 9 MB. At `still` the real client's C heap holds 535 MB in use and 110 MB free but not returned (the world's start leaves it: a trim after the loading screen, MEM2c, returns it); the sprites' CPU pixels are 111 MB of the in-use part (MEM2b); the rest of the 1,035 MB is the video driver's mirror, mapped files and the Lua VM.

## What this page could not give

- The in-game phases (above): the world alone is over the 2.5 GB watchdog.
- The video memory of a world (the same).
- The owner's figures (about 900 MB at launch matches: 981 to 1,017 MB here; "about 90 MB after the thunder" and "about 300 MB in the game" do not match a Linux run with free memory): which program, which column and which build he read is in the queue.
- Heaptrack could not be used beyond the first seconds (its analysis of this client's raw file stops after 2 s); jemalloc's profiler replaced it.

## Allocators (MEM9, 2026-11-14)

The allocator comparison (glibc, glibc with trim or tuned knobs, jemalloc, mimalloc, rpmalloc: resident by phase, worlds dropped one after another, world-start time, frame time, micro benchmarks) is
[allocators](allocators.md); the client's Cargo features `alloc-*` pick one, the default stays glibc. In the world (`still`) glibc-tuned is 11 % below the default, jemalloc 6 % below, mimalloc 2 % above and
rpmalloc 15 % above; the three non-glibc allocators start a world about 10 % faster; no allocator moved the frame time beyond the noise.
