# Start-up time to the main menu

Role: harness author (performance). Measured 2026-11-11 on the development machine (Ryzen 9 9950X3D, 32 threads, 60 GB, RTX 5080, ZFS home), with other agents
building and running on it. Rule of this page ([parity-cost](parity-cost.md)): only measured rows and their source. Tool and how to rerun: `tools/bench/startup_menu.py`
([README](../../tools/bench/README.md)).

```
python3 tools/oracle/resource_guard.py run --role startup -- python3 tools/bench/startup_menu.py run --rounds 5 --control --keep-frames
python3 tools/bench/startup_menu.py report .local/bench/startup/<run-id>
```

## What was measured

The stock client (`.local/oracle-install`, its own JRE, `-Xmx3072m -XX:+UseZGC`, the client mod `pzr_boot` that prints the clock at each boot event) against
`pz-client -nosound -cachedir=<scratch> pzr --no-vsync --fixed-size --window 1280x720` (the release binary, copied into the run folder first; no build was run;
the two batches used the binary of 22:47 local time, the ours-without-options-file batch that of 23:04; the newest on disk at the end was 23:09).

**Boots** (owner definitions, 2026-11-11):

- **Cold** = the boot that shows the terms screen. What decides it: the option `termsOfServiceVersion` of `options.ini` in the scratch cache folder. The stock shows the terms
  dialog when it is not 1 (a fresh home has no file: the key is missing); accepting writes `termsOfServiceVersion=1` (checked at the end of the cold boots, all 20 of the two batches, ours and the stock's).
  The script writes an options file with the window size, zero volumes and no terms key, and clicks ACCEPT 0.3 s after the dialog is seen (a quick player).
  Ours reads the same file and the same key and shows the dialog too, **drawn over the finished menu** (the stock draws it on its own screen, before the menu exists).
  Ours with **no options file at all** starts with the terms accepted (deviation D122) and shows no dialog; that is a third series below.
- **Hot** = the next boot from the state the cold boot left (same home, terms accepted).
- **Files not in the page cache: not possible here.** The install is on ZFS; `posix_fadvise(DONTNEED)` drops the pages but the ARC keeps the data (the read after it took
  8 ms for 66 MB against 3 ms warm), and `drop_caches` needs root. So the files were warm for every boot (other agents used the same install in the hour before), and cold
  here differs from hot only in the first-run state: terms dialog, a fresh home (no graphics cache, no logs, no options file) and the click that accepts.
- A round is stock cold, ours cold, stock hot, ours hot (A B A B), five rounds a batch, every boot in a home of its own, the same private displays for the whole batch.
  The machine was never quiet. Per boot the harness records the load average and any `rustc` or `cargo` (below).

**Picture route** (both sides): a 1280x720 window, grabbed by `ffmpeg x11grab` at 60 frames a second into 320x180 grey frames; times are the harness's clock when it read a
frame (60 Hz grid plus a few ms of pipe). The stock draws with OpenGL in a headless gamescope compositor at 60 Hz (GPU; the root window of that display stays black, so ffmpeg grabs
the game's window, restarted when the game resizes it from 640x480). Ours draws with Vulkan, which that compositor hides from X, so it runs on a private Xvfb (real GPU, as
`run_client.py` does) and ffmpeg grabs the root. Sound: stock with `silent_audio_env` and zero volumes, ours `-nosound` and `PZR_AUDIO=nosound`. The harness reads `pactl` for streams of the process tree at the end of every boot and fails the batch on one; that check came after batches D and E, a later one-round run saw none (the silence of D and E rests on the silent environments).
Vsync: the stock logs `VSync: OFF`; ours `--no-vsync`. The pointer is moved to a blank spot before every boot (the display keeps the last boot's pointer, which would
hover OPTIONS at once; found in a first batch, which was thrown away).

**Phases**, seconds from just before the process is started (`t0`):

| Phase | Rule |
|---|---|
| window | a window of the client exists on its display (polled every 10 ms) |
| first non-black frame | at least 20 pixels above grey level 24 (stock: the photosensitivity warning of the logo state, drawn while the rest still loads; ours: its first picture) |
| terms dialog shown | the dialog's picture fills its box (at least 50 percent of the box above level 50; 0.67 measured, at most 0.28 elsewhere) |
| terms dialog gone | the same rule false for 3 frames after the click |
| main menu drawn | the QUIT item, the last of the menu's item column, is drawn (3 frames in a row); nothing before the menu draws there |
| hover effect | after the script's pointer moves between OPTIONS and a blank spot every 80 ms (starting when the menu is seen), the OPTIONS row is at least 19 levels brighter than the strip beside it (the light box behind the item; 14 at most before it) |
| options screen after click | the QUIT item is gone for 2 frames after the click on OPTIONS (the options screen replaces the menu) |

The title logo of the stock's menu fades in over about six seconds after the menu appears; "menu drawn" is the first frame of the menu with its items, not the end of that fade.
Hover and click latency are from the end of the `xdotool` call to the frame that shows the effect.

**Process figures:** the process tree, every 50 ms (`/proc`): resident memory at the menu (the sample nearest the menu frame), the largest sample and the kernel's high-water mark at the
end (after the options screen was opened and a second more), and cpu time (user plus system, all threads) to the menu and at the end. The display servers (gamescope and its Xwayland,
Xvfb) and ffmpeg are not in the tree.

## Result

Seconds from process start, median (min to max) of 5 boots. Batch D ran at a load average of 5 to 8 (one `cargo` in the last round); batch E at 6 to 22 (`rustc` and `cargo` of another
agent in 3 of 20 boots, a load climbing to 22). Raw: `.local/bench/startup/20261112T035041Z` (D) and `20261112T035625Z` (E), both gitignored.

**Batch D (quieter)**

| phase | stock cold | stock hot | ours cold | ours hot |
|---|---|---|---|---|
| window exists | 0.80 (0.79 to 0.86) | 0.80 (0.78 to 0.82) | 1.31 (1.07 to 1.45) | 1.11 (1.05 to 1.26) |
| first non-black frame | 1.95 (1.92 to 2.02) | 1.95 (1.88 to 2.21) | 1.52 (1.28 to 1.67) | 1.31 (1.25 to 1.47) |
| terms dialog shown | 11.28 (11.18 to 11.67) | none | 1.52 (1.28 to 1.67), over the menu | none |
| terms dialog gone after the click | 12.25 (12.13 to 12.60) | | 2.07 (1.83 to 2.22) | |
| main menu drawn | 12.47 (12.33 to 12.80) | 11.82 (11.65 to 12.14) | 1.52 (1.28 to 1.67), behind the dialog | 1.31 (1.25 to 1.47) |
| hover effect | 12.60 (12.47 to 12.93) | 11.95 (11.78 to 12.28) | 2.15 (1.91 to 2.29) | 1.43 (1.36 to 1.57) |
| options screen after click | 14.53 (14.40 to 14.87) | 13.88 (13.70 to 14.21) | 4.08 (3.85 to 4.25) | 3.36 (3.30 to 3.58) |
| hover latency | 0.10 (0.09 to 0.11) | 0.10 (0.09 to 0.10) | 0.06 (0.06 to 0.08) | 0.08 (0.06 to 0.08) |
| click latency | 0.02 (0.00 to 0.04) | 0.01 (0.00 to 0.02) | 0.00 (0.00 to 0.02) | 0.00 (0.00 to 0.01) |
| resident at the menu, MB | 2846 (2754 to 2899) | 2871 (2701 to 2946) | 523 (510 to 592) | 555 (522 to 608) |
| resident peak (sampled), MB | 3501 (3247 to 3556) | 3360 (2820 to 3568) | 881 (880 to 885) | 881 (880 to 882) |
| resident high-water mark, MB | 3540 (3288 to 3585) | 3353 (2820 to 3598) | 881 (880 to 885) | 881 (880 to 882) |
| cpu to the menu, s | 52.7 (51.7 to 55.0) | 49.5 (48.9 to 49.9) | 1.40 (1.26 to 1.41) | 1.31 (1.29 to 1.35) |
| cpu at the end, s | 66.1 (64.2 to 70.5) | 65.5 (63.4 to 67.2) | 5.09 (5.00 to 5.18) | 4.50 (4.44 to 4.53) |

**Batch E (loaded)**

| phase | stock cold | stock hot | ours cold | ours hot |
|---|---|---|---|---|
| window exists | 0.95 (0.79 to 1.02) | 1.00 (0.97 to 1.06) | 1.60 (1.42 to 2.25) | 1.46 (1.27 to 2.16) |
| first non-black frame | 2.46 (2.11 to 3.06) | 2.47 (2.36 to 3.52) | 1.96 (1.88 to 2.68) | 1.84 (1.61 to 2.62) |
| terms dialog shown | 13.01 (11.71 to 13.58) | none | 1.96 (1.88 to 2.68) | none |
| terms dialog gone after the click | 14.06 (12.64 to 14.70) | | 2.51 (2.43 to 3.25) | |
| main menu drawn | 14.27 (12.86 to 14.91) | 13.57 (13.04 to 14.67) | 1.96 (1.88 to 2.68) | 1.84 (1.61 to 2.62) |
| hover effect | 14.42 (12.99 to 15.06) | 13.70 (13.18 to 14.78) | 2.57 (2.51 to 3.35) | 1.96 (1.74 to 2.77) |
| options screen after click | 16.36 (14.93 to 17.00) | 15.64 (15.11 to 16.73) | 4.54 (4.46 to 5.28) | 3.91 (3.68 to 4.69) |
| hover latency | 0.09 (0.09 to 0.11) | 0.09 (0.08 to 0.10) | 0.08 (0.06 to 0.10) | 0.08 (0.08 to 0.11) |
| click latency | 0.02 (0.01 to 0.03) | 0.01 (0.00 to 0.02) | 0.01 (0.01 to 0.01) | 0.01 (0.01 to 0.02) |
| resident at the menu, MB | 2819 (2673 to 3164) | 2789 (2660 to 2854) | 521 (519 to 534) | 516 (503 to 535) |
| resident peak (sampled), MB | 3121 (2979 to 3692) | 2982 (2820 to 3429) | 875 (874 to 878) | 876 (873 to 879) |
| resident high-water mark, MB | 3121 (2995 to 3692) | 2982 (2820 to 3429) | 875 (874 to 878) | 876 (873 to 879) |
| cpu to the menu, s | 57.9 (54.5 to 58.9) | 54.2 (53.1 to 55.6) | 1.68 (1.61 to 1.97) | 1.67 (1.50 to 1.94) |
| cpu at the end, s | 75.0 (67.9 to 76.5) | 71.4 (70.7 to 73.1) | 5.49 (5.45 to 5.82) | 4.98 (4.79 to 5.29) |

**Ours with no options file at all** (5 cold and 5 hot, `--ours-fresh`, load 4.4 to 5.4; `20261112T040653Z`): no dialog (D122). Main menu drawn 1.26 (1.25 to 1.75) cold, 1.31 (1.27 to 1.33)
hot; hover 1.38 and 1.43; options screen 3.31 and 3.36; resident at the menu 553 and 520 MB; cpu to the menu 1.29 and 1.31 s. Fresh and repeated are the same within the noise.

**The stock's own clock** (the mod's stamps, medians of 5, batch D then E): the engine finishes loading (`OnGameBoot`) at 5.70 and 5.73 s cold and hot (E: 7.45 and 7.34); the logo
screens (a photosensitivity warning, then the studio logo) then run a fixed 5.5 s unattended (terms screen entered at 11.21 and 11.23 s; E: 12.95 and 12.82); the first menu draw is
at 12.22 s cold (the terms dialog accepted 0.3 s after it appeared, plus the click) and 11.60 s hot (E: 14.01 and 13.33). So of the 11.8 s hot boot of batch D, 5.5 s are the logo
dwell (a click skips it; the script does not click it away).

## Reading

- **Stock, hot, to the menu: 11.82 s (11.65 to 12.14) in the quieter batch, 13.57 s (13.04 to 14.67) loaded. Ours (`--menu`): 1.31 s (1.25 to 1.47) and 1.84 s (1.61 to 2.62).**
  These two numbers are not a ratio of start-up speed; see "Not comparable".
- Cold against hot, stock: the menu is 0.65 s (D) and 0.70 s (E) later cold, which is the terms dialog's round trip (it appears, the script reacts 0.3 s, the click, the dialog's exit and
  the menu's entry: terms entered to first menu draw 1.01 s cold against 0.37 s hot by the stamps in D). Boot work before the logo is the same cold and hot (`OnGameBoot` 5.70 against 5.73 s):
  a fresh home costs the stock nothing measurable here. The window, first frame and the 5.5 s dwell are the same cold and hot.
- Cold against hot, ours with the options file: first frame and menu 1.52 against 1.31 s in D (0.2 s, 16 percent; ranges overlap) and 1.96 against 1.84 in E (6 percent, inside the noise).
  Without an options file there is no difference (1.26 and 1.31). The dialog is a part of the menu picture, so "terms shown" and "menu drawn" are the same frame.
- **Noise.** Between the two batches the stock's hot menu moved 15 percent (11.82 to 13.57), ours 40 percent (1.31 to 1.84): the other agents' builds and runs hurt ours more in relative
  terms (a start of 1.3 s is mostly one thread's short work, and the machine's load average of 20 is cpu pressure). Inside a batch, with a load of 5 to 8, the spread (min to max) of
  the stock's hot menu is 4 percent and ours 17 percent. Any gap under about 10 percent here is inside the noise: cold against hot of ours (D 16 percent, E 6 percent) is at the edge and
  the 5-boot batch cannot settle it; hover and click latency (0.0 to 0.1 s) are one frame of the grabs and below what this method resolves.
- **Capture cost.** One hot boot per side per round ran with no capture (stock: its own stamp of the first menu draw; ours: `--frames 1`, start to exit). Stock 11.65 s (11.47 to 11.99)
  against 11.60 s in the captured boots (D), 12.82 against 13.33 (E, load climbing): no cost beyond the noise. Ours 1.57 s (1.53 to 1.78) start to exit against 1.31 s first non-black frame (D);
  the exit includes the teardown, so the capture does not slow it visibly (E: 3.09 against 1.84 under a load of 15 to 22, one boot at 1.58).
- **Process cost.** Stock at the menu: 2.8 GB resident, 49 to 58 s of cpu in 12 to 14 s of wall (about 4 cores: the JIT, the garbage collector and the loader threads), a peak of 3.0 to 3.7 GB
  (the heap is fixed at a 3 GB ceiling and ZGC takes it as it grows, so this is the heap policy as much as need). Ours: 0.5 to 0.6 GB at the menu, 1.3 to 1.7 s of cpu, a peak of 0.88 GB (after the
  options screen was opened). Ours' cpu to the menu is about 3 percent of the stock's and its resident memory 19 percent, on a menu that does less (below).

## What each side includes

Stock, hot, from the console log and the mod's stamps (seconds are batch D): the JVM starts and creates its 640x480 display (window at 0.8 s); fonts, networking libraries, mods,
translations, the first texture packs (UI and others), the scripts (items, recipes, entities, clothing), the Lua of `shared` and `client`, the sound bank event, the eight world texture
packs, the models and animations (`OnGameBoot` at 5.7 s); then the logo state (about 5.5 s of fades, a click skips it) and the terms state (the dialog only when the option says so), and the
menu state: the interface Lua builds the menu, the engine draws the room's background video and the menu fades in its logo.
Ours with `--menu` (a development mode, `docs/dev/running-the-client.md`): the process starts, the Lua host boots the client role of the shipped Lua to the main menu and draws it with
`pz-render-ui`; the picture behind the interface is black (no background video); no world texture packs, models or animations are loaded; there is no logo state and no terms state (the dialog
is the Lua's panel over the menu); the sound backend starts with no output device (`-nosound`).

## Not comparable (no ratio is claimed)

- The stock's work before `OnGameBoot` (world texture packs, models, animations, scripts) is not done by `--menu` at all; the 5.5 s logo dwell is a fixed wait the stock has and ours does not.
  The first is real start-up work that a playable ours will also have to do (to-playable, phases 3 to 5); the second is a design wait. A "1.3 s against 11.8 s" is therefore a start of a menu
  viewer against a start of the game.
- First non-black frame: the stock's is the photosensitivity warning drawn at 2.0 s while the rest loads; ours is the finished menu. Not the same event.
- Terms: separate screen on a black background against a panel over the menu; the times of "terms shown" are not comparable, and ours' "menu drawn" in cold boots is behind the dialog.
- Display route: OpenGL in gamescope (the stock) against Vulkan on Xvfb (ours); gamescope adds its own frame latency to the stock's frames (not measured; the stock's stamp of the first menu draw is
  0.2 to 0.3 s before the grabbed frame), Xvfb copies each picture. The pictures are grabbed the same way, the latency is not the same.
- Memory is the JVM's heap policy (3 GB ceiling, ZGC) against an allocator that takes what it needs.
- The process figures stop after the options screen opened; the stock's menu video keeps its decoder running, ours has none.

## Left

- A boot with the files out of the page cache needs root (`echo 3 > /proc/sys/vm/drop_caches`) or a machine without ZFS; ask the owner if the cold number matters on its own.
- Ours with the world (`pzr play`) and the stock's solo world start: not measured (the stock's takes minutes; the screens oracle's runs are the model).
- A quiet machine: all runs shared it with building agents; a rerun at night would tighten the ranges.
- The unattended logo dwell could be clicked away by the script to compare the engine boot alone (`OnGameBoot` to first menu), which the stamps already give (5.7 s).
