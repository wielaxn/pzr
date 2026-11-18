# Video: the install's Bink runtime, the videos the game plays and how

Ledger ids: ui.video.load.001, ui.video.calls.001, ui.video.audio.001, ui.video.titles.001, ui.video.pacing.001, ui.video.picture.001, ui.video.fallback.001, ui.video.threads.001
Tier: exact for what is on the screen (frame number against time, picture region, which video when); free for how the decoder is called
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/video.md". Sibling specs: [audio/ui](../audio/ui.md) UA27 to UA31 (no video has audible sound; the decoder options), [boot-and-flow](boot-and-flow.md)
B30 and B33 (the game modes' video names, the title screen without the video), [fonts-and-text](fonts-and-text.md) (the rich text panel that draws the Lua's videos), [drawing](drawing.md).
Design precedent: [audio design](../../docs/design/audio.md) section 3 (the FMOD loader: run-time load by path, symbol lookup by name, version gate, silent fallback).

Tags: **must match** = what the stock shows, or an owner rule; **ours free** = an implementation choice. Confidence of a fact is one of **measured** (stock run or our own file
reading, the run id is named), **data** (the install's files read as data), **public doc** (a public document, URL in the list at the end), **source only** (read in the decompiled game or the shipped
Lua and not reproduced by a run; the shipped Lua counts as class A behaviour) and **missing** (no allowed source gives it; see `QUESTIONS.md` `ui.video.*`).

## Behaviour

The game shows videos in four places: the main menu's background (the title video), the preview of the chosen game mode or challenge on the new game screen, the map demo on the spawn region
screen and the survival guide's clips. They are pictures only: no video in the install has audible sound (audio/ui UA27 to UA31). The stock decodes them with Bink video runtimes
of the install and uploads each new frame as an RGBA picture. Ours loads the install's own runtime `natives/libBink2x64.so` at run time, decodes pictures only, and shows the same frame at the same time.
When the runtime cannot be loaded, the stock's own still-picture path is used.

## Inputs

The install's `media/videos/` (and the same path in each active mod's version and common folders), the option `doVideoEffects` (default true; the menu turns it off below 8 GiB of memory, boot-and-flow B14),
the window size, the wall clock.

## 1. What the files are

VD1. **The files are Bink 1 revision `i`, one is Bink 2.** Read as data from the first 44 bytes of every file in `media/videos/` (layout: public doc P8; checked against all 106 files): the signature is `BIKi` (Bink 1, codec revision `i`)
in **105 files**: `title_screen_background.bik`, 22 previews and demos in the folder, 82 clips in `survival_guide/`; and `KB2n` (Bink 2, revision `n`) in **one** file, `guide_combat_2.bk2`. The earlier statement that the `.bik` files are Bink 2 is wrong;
the install's runtime plays both (UA31: it opened the title video and a preview). `guide_combat_2.bk2` and `HouseInTheWoods.bik` are named by no shipped Lua file (grep of `media/lua`) and no game mode: they are not played by the shipped game. **measured/data.** must match (the table below).

| Group | Files | Size | Rate | Frames | Audio stream |
|---|---|---|---|---|---|
| Title background | `title_screen_background.bik` | 1920 by 1080 | 60/1 | 1800 (30.0 s) | none |
| Game modes | `Apocalypse` 691, `Outbreak` 661, `Rising` 675, `Extinction` 650, `Sandbox` 659, `Challenges` 560 (`.bik`) | 1920 by 672 | 30000/1001 | as listed | 1, silent |
| Challenge previews | `28_minutes_later` 301, `winter_is_coming` 303, `top_of_the_world` 303, `a_really_cdday` 303, `HouseInTheWoods` 299 | 1920 by 672 | 30000/1001 | as listed | 1, silent |
| Map demos (the map info's `demoVideo`) | `Muldraugh` 441, `Rosewood` 441, `Riverside` 438, `Westpoint` 441, `Echocreek` 443, `Ekron` 443, `FallasLake` 443, `Irvington` 442, `MarchRidge` 443, `Brandenburg` 443, `ValleyStation` 443 | 1920 by 1088 | 25/1 | as listed | 1, silent |
| Survival guide | `survival_guide/sg_<entry id>.bik`, 82 files, 76 to 525 frames | 960 by 480 | 15/1 | per file | 1, silent |
| Not played | `guide_combat_2.bk2` (Bink 2, 432 frames) | 1920 by 1080 | 60/1 | 432 | 1 |

A still twin `<video file name>.png` sits next to nine of them (`CDDA.bik.png`, `Echocreek`, `guide_combat_2.bk2`, `HouseInTheWoods`, `Muldraugh`, `Riverside`, `Rosewood`, `Westpoint`, `WinterIsComing`; note `CDDA.bik.png` names no video of the folder).
The rich text panel shows the twin named after the video (`media/videos/<name>.png`) in the video's place when `doVideoEffects` is false (VD21).

## 2. Loading the runtime

VD2. **Which library, where, how.** The runtime is `<install>/natives/libBink2x64.so` (x86-64 Linux ELF, 262,400 bytes, SHA-256 `0b737b80c816fd820de2bee1cf23938818b182bd7d9b1c437445d7e91fc8fe9c` in the pinned build; the size and the hash are
the identity of the pinned build's file, read as data). It is opened at run time by its path (`dlopen`, as the FMOD loader does: `libloading`), kept open for the process, and its functions are looked up **by name** (`dlsym`) from the list in VD4.
It is never linked at build time, never copied, bundled or shipped, and the build must not need it (the binary has to start where the game is not installed). The wrapper `natives/libbink64.so` (a C++ library with the Java bridge's entry points) is **not** used. must match (owner rule, 2026-11-12;
[legal-notes](../../docs/legal-notes.md) "Bink").

VD3. **Missing library or symbol.** If the file is absent, cannot be opened, or one of the names of VD4 is missing, the video support is off for the whole run: the title screen uses the still picture (VD20), a request for a video from Lua
gets nil (VD21). One log line says which of the three happened. Never abort, never retry per frame. must match (the stock's own failure path: VD20, VD21); the log line is ours free.

VD3a. **Identity check.** Only the pinned build's file is known to match the calls below. If the file's size or hash differs, the loader still tries it but checks every open (VD7); any disagreement turns video support off for the run. ours free (no public version call is known: `QUESTIONS.md` `ui.video.version.001`).

## 3. The calls (what the public documents give)

The runtime exports the plain C interface of the Bink SDK. The public headers and notes describe **Bink 1.x for Windows, 32 bit**; the install's file is the 64-bit Linux runtime of the newer SDK (public doc P6: Linux 64-bit support since 2012, P7: "Bink 1 and Bink 2", a library that needs only pthreads and glibc).
On x86-64 Linux there is one calling convention, so the Windows `stdcall` marking of the old headers has no meaning; the functions are ordinary `extern "C"`. Types: `u32` and `s32` are 32 bits, `HBINK` is a pointer (null means failure). The pointer size changes the offsets of the later fields of the information block
but not the first seven (VD5). **Every row's confidence says how far the public documents reach; "missing" rows are not to be guessed.**

VD4. **The call sequence of a picture-only player.** must match for the order and the arguments; the exact flag values marked "missing" are the owner's to release (QUESTIONS `ui.video.abi.001`).

| Step | Call (as published) | Arguments | Result | Source | Confidence |
|---|---|---|---|---|---|
| 1 no sound | `BinkSetSoundTrack(u32 total_tracks, u32* tracks)` | `(0, NULL)`, once before the first open | nothing | P5 (Bink 2, 32-bit library, used to read no audio), P1 (prototype) | prototype: public doc, high; effect of `(0, NULL)` on x64: medium (a third-party sample on the 32-bit Bink 2 library); see VD9 |
| 2 open | `BinkOpen(const char* name, u32 flags)` | the file path as a C string; `flags`: the "sound track" bit `0x00004000` (P1, P5) so that the track list of step 1 is the one used; no memory or file-handle bit (`0x04000000` memory image, `0x00800000` handle, P1) | `HBINK`, null on failure | P1, P2, P3, P4, P5 | prototype high; flag meanings: names only (the public headers list values, not meanings): medium; value for "no frame buffers" is `0x00000400` in P5 and is **not** wanted (we need the buffers) |
| 3 information | read the first seven `u32` of the block `HBINK` points to | offsets 0, 4, 8, 12, 16, 20, 24: width, height, frame count, frame number (the frame to be shown, 1-based), last frame decoded, rate numerator, rate divisor (rate = numerator over divisor) | | P1 (field comments), P2, P3, P4 (offsets), P5 (the third and fourth fields compared to find the last frame) | public doc: high for 32-bit; on x64: medium, measured by UA31 (title: 1920, 1080, 1800, 60 per second), which equals what VD1 read from the file |
| 4 decode | `BinkDoFrame(HBINK) -> s32` | the handle | **missing** (the headers say only that it returns a number) | P1, P3, P4 | prototype high; result meaning missing |
| 5 copy | `BinkCopyToBuffer(HBINK bnk, void* dest, s32 destpitch, u32 destheight, u32 destx, u32 desty, u32 flags) -> s32` | `dest` our buffer; `destpitch` bytes per destination row; `destheight` rows of the destination; `destx`, `desty` offset; `flags` = a surface-format value or-ed with a copy-mode value | **missing** (result), **missing** (channel order of each surface value, row order, whether a short destination crops, which copy-mode value) | P1, P2, P3 | prototype high; the surface values are published as numbers only: 32-bit surfaces are `3`, `4`, `5`, `6` (`BINKSURFACE32`, `32R`, `32A`, `32RA`), copy modes include `0x80000000` ("copy all") and `0x70000000` ("no scaling"); meanings **missing** |
| 6 next | `BinkNextFrame(HBINK)` | the handle | nothing; the frame number moves to the next frame | P1, P3, P4 | prototype high; wrap at the last frame **missing** (VD12) |
| 7 seek | `BinkGoto(HBINK, u32 frame, s32 flags)` | `frame` 1-based; `flags` **missing** | nothing | P1, P3, P4 | prototype high; flags missing |
| 8 close | `BinkClose(HBINK)` | the handle | nothing | P1, P3, P4 | high |

Every "missing" in this table is settled by the black-box measurements below (rows BB1 to BB21); the rules VD8 to VD10 and VD13 stay as written, with the values the rows give.

Not called: `BinkSetSoundSystem` and the sound-device functions (VD9), `BinkWait` (the player paces by the clock, VD13), `BinkPause`, `BinkSetVolume`, `BinkGetRects` (dirty rectangles; we copy whole frames), the frame-buffer registration and GPU functions of the newer SDK (not in any public document read).

VD5. **The information block.** Only the first seven `u32` fields are read (VD4 step 3); nothing at a later offset (pointers make them differ between the 32-bit headers and the 64-bit library). The frame number is 1-based: the last frame shows `frame number == frame count`.
After open, the player compares width, height, frame count and rate with the numbers VD6 reads from the file's own header; a difference is a failed open (VD3a, VD21). must match for the reading, ours free for the check. public doc P1 (field comments), P5, measured UA31.

VD6. **The file header read by the player itself.** The container's first 44 bytes (public doc P8, checked on all 106 files): signature (4 bytes), file size minus 8 (u32 at 4), frame count (u32 at 8), largest frame (12), width (20), height (24), rate numerator (28), rate divisor (32), flags (36), number of audio tracks (40).
Little-endian. Every shipped `.bik` has the same layout; `guide_combat_2.bk2` has a different flags word and is not played. The player reads these to size its buffers before calling the library and to check VD5. ours free, data.

VD7. **Cross-check at open.** The width, height, frame count and rate of the library's block must equal VD6's; the title file must give (1920, 1080, 1800, 60/1). See VD5. ours free.

VD8. **Pixel buffer.** The texture the game uploads is RGBA, 8 bits per channel, 4 bytes per pixel, first row at the top (source only, plus measured: the pictures' colours equal a reference decode within 1.3 of 255, VD18), the size the Lua asked for (VD17), opaque. The copy in step 5 must therefore produce **R, G, B, A in memory order** with alpha 255
and the top row first; which surface value does that, and whether a negative pitch or the surface name flips rows, is **missing** (the public header gives numbers, not channel orders). A fallback that needs no such fact: ask for the library's 32-bit surface, then swap bytes in Rust (a test on a known frame decides). ours free for the method.

VD9. **Audio off.** The player never registers a sound system and never opens an audio device, and a decode of a clip with an audio track must not make a sound or open a device. The facts: (a) `title_screen_background.bik` has no audio stream (VD1 table, data); (b) every other file's audio is digital silence (audio/ui UA27, measured); (c) UA31 measured, with ctypes and no sound system registered, that the runtime opened two files, decoded and copied
frames and touched no audio device; (d) the public sample for the 32-bit Bink 2 library (P5) sets the sound track list to nothing with step 1 and passes the sound-track bit at open to read a file with no audio playback. **Missing:** whether step 1 plus the bit is needed or whether opening with flags 0 and no sound system is already silent in the x64 library, and the effect on a file's audio data (it is skipped or read and dropped).
The stock needs an OpenAL device for its wrapper to start (UA30); ours must not. must match (no sound), flags: missing.

VD10. **Threads and cost.** (a) A handle must not be used by two threads at once; calls on different handles from different threads need no mutex (public doc P6, version 1.9p: "safe to call Bink from multiple threads using different HBINK handles without using a mutex"). The library may start threads of its own
(public docs P6 and P7 mention worker threads and threaded input; the flag that stops threaded input, `0x08000000`, is not needed). (b) Several files can be open at once: the stock keeps the title video and up to seven others open together (UA29; VD16). (c) **Cost per frame is missing** from the public documents for these files (P7 gives "4K in a few milliseconds" for Bink 2 on a current PC; the files here are Bink 1). Budget to measure in VID1: decode + copy of a 1920 by 1080 frame at 60 per second must stay inside 16.7 ms on one worker thread; a copy is 8.3 MB (1920 by 1080 by 4 bytes), a 1920 by 672 frame 5.2 MB, 960 by 480 1.8 MB.
Memory: one handle holds about two decoded frames of 4:2:0 data (3.1 MB a frame at 1920 by 1080 by this arithmetic, not read from a document) and the input buffer; `0x00002000` (preload the whole file) must not be used (the title file is 87 MB, the survival guide 176 MB).
ours free (one worker thread owns every handle; the render thread takes only finished frames; double buffer); (a) must match.

## 4. What the game plays, when, and how

VD11. **The title video.** At the main menu with `doVideoEffects` true the background is the video `title_screen_background.bik` (1920 by 1080, 60 per second, 30.0 s, no audio). It is opened at the first draw of the menu's background, drawn every frame
as a rectangle **fitted to the window at 16:9 and centred**: with the screen `W` by `H`, `scale = min(W / 16, H / 9)` (float), width = `int(scale * 16)`, height = `int(scale * 9)`, x = `(W - width) / 2`, y = `(H - height) / 2` (integer divisions), white tint, alpha 1, over a black fill of the whole window. The still pictures and the
lightning overlay of audio/ui UA6 and boot-and-flow B33 are **not drawn while the video plays** (the video carries its own lightning). When the menu is left, a black overlay fades in over **250 ms** (alpha = elapsed ms over 250, capped at 1) while the video keeps playing; at full black the video is closed and its picture released.
must match. source only for the geometry and the fade; measured (`vid0-title-20261112T071817Z-7c147c`, 157 pictures at 1280 by 720) for "video fills the window at 16:9 and loops".

VD12. **Looping and pacing of the title video.** The video plays **at the file's rate on the wall clock** and **loops without a visible gap**. Measured (`vid0-title-20261112T071817Z-7c147c`, pictures about every 0.5 s for 75 s, paired with an ffmpeg decode of the file, 320 by 180, right 60 % of the picture): fit **59.945 frames per second**,
the loop period from picture to picture 30.05 s (median of 67 pairs, spread 29.6 to 30.13 s, resolution 0.5 s), frame at 0.0 s of the run 361 (the video started about 6 s earlier, at the menu's first draw), no black or repeated picture at the loop point. The play position is `floor(rate * elapsed) mod frame count` with `elapsed` measured from the video's first draw (VD14).
must match; how the wrap is done (BinkGoto to frame 1 or a wrap by BinkNextFrame) is **missing** (QUESTIONS `ui.video.loop.001`).

VD13. **Pacing by the clock, late frames skipped.** The stock decodes ahead on a worker, shows a new frame only when the clock says the next frame is due (between those moments the old picture stays and nothing is uploaded), and when the clock is more than a frame ahead it **skips** frames instead of playing them slowly (source only; consistent with the measured rate, the pairing
at a scene cut within one frame: preview run `vid0-preview-20261112T072052Z-333fa2`, shot a037 at 11.10 s shows the first frame of a cut at the frame predicted by the fit). Ours: choose the frame by the clock (VD12's formula with the file's own rate), decode forward to it, drop frames that are late, upload only when the frame changed.
Tolerance for the harness: the paired frame within **1 frame** of the clock's (residuals of the fits: 0.75 and 0.86 frames, 7.5 frames for the 0.5 s-spaced title pictures whose timestamps jitter). must match.

VD14. **When the clock starts and stops.** The clock of a video starts at its **first draw** and runs only while the video is drawn: measured on the new game screen: the Apocalypse preview was opened at start (UA29: the log shows two videos opened at start) but showed **frame 0.08** at the click that revealed it (`vid0-preview-20261112T072933Z-5e2856`, fit 29.932 frames per second over 17 pairings, largest residual 0.75
frame); `Outbreak`, opened when chosen, showed frame 14 after 0.5 s (rate 29.95); and when the first preview was chosen again after 8 s of being hidden it continued at **frame 410** where it had stopped (about 400 at the hide, fit 30.04 per second afterwards), it did not jump forward by the hidden time and did not restart.
So a hidden video's position is kept and it resumes from there. A short pause of drawing (a hitch of a few frames) is not measured: whether the clock catches up by skipping or loses the time is **missing** (QUESTIONS `ui.video.gap.001`); until measured, resume from the stopped frame when no draw happened for **more than 1 s** and follow the clock otherwise. ours free for the unmeasured threshold. measured.

VD15. **Texture size and picture region of a Lua video.** The Lua asks for a video by file name, width and height (`getVideo(name, width, height)`; the engine makes a texture of exactly that size). The pictures of the file are placed in it **without scaling, top left aligned: the top `height` rows and left `width` columns of the frame; rows or columns beyond are cut**.
Measured on the preview: the file is 1920 by 672, the Lua's size is 1920 by 658; the drawn picture matches the **top 658 rows** of the decoded frame (mean absolute difference 1.29 to 1.58 of 255 against 8.1 for the whole frame scaled, 9.3 for a centred crop and 11.3 for the bottom crop;
`vid0-preview-20261112T072052Z-333fa2`, picture a010, frame 113, position (67, 26) size 1145 by 396 in the 1280 by 720 window). The map demos (file 1920 by 1088, Lua size 1920 by 1080) follow the same rule (source only, not measured); the survival guide's size equals the file's (960 by 480). A texture larger than the file is not met by any shipped data (ours free).
The title video asks for 1920 by 1080 and the file is that size. must match.

VD16. **Which files are open, when, and how many.** The title video is opened at the first draw of the main menu's background and closed when the menu is left (VD11). The Lua's videos are opened by the global `getVideo` when a rich text panel with a video tag is laid out (the new game screen lays out the first mode's preview at start; the other modes' previews when chosen; map demos and guide clips
when chosen) and **all are closed when the loading screen of a game starts** (source only). A file requested twice gets the **same** video (one decode, shared) while it is open. A file that failed to open once is **not tried again** in the run (source only). A name containing `..` gets nil. Mods: the file is looked up as `media/videos/<name>` in each active mod's version folder, then its common folder, **the last mod that has it wins**, then in the install; ours must do the same
(source only; the mod order is the load order). Up to seven videos are open together on the new game screen path (title, six modes); ours may close a video that is not drawn and reopen it, as long as VD14's position is kept. ours free for closing; must match for the lookup order.

VD17. **The rich text panel's part.** The shipped Lua draws a video by calling `RenderFrame()` on the video object once for every draw of the panel and then drawing the video object scaled like a picture at the place the panel computed (a scaled texture draw, full picture, the panel's transparency as alpha, white tint). On the new game screen
(1280 by 720): the preview is placed at (67.5, 26) with size **1145 by 396** (source: the screen's layout, the video aspect 1920 by 658; measured). The engine's part: `RenderFrame()` makes the next frame current by the clock (VD13), and drawing the video object draws the current frame; the first draw before any frame is ready shows an empty (transparent or black) picture for at most the open time (source only).
must match for the calls; the layout numbers are the Lua's own.

VD18. **Colour and sampling.** The frames of the stock's preview equal an ffmpeg decode of the same file with its default YUV to RGB conversion within **1.3 of 255 mean absolute difference** after the same scaling (box average, picture a010); bilinear 1.6, nearest 2.1. The decode of the library and the conversion are therefore the standard ones (no tint, no gamma);
the harness compares at tolerance 3 of 255 mean absolute difference per channel per picture (own reference: ffmpeg decode of the file, resampled to the drawn size with the same filter as our painter). measured (`vid0-preview-20261112T072052Z-333fa2`). ours free for the sampler (nearest or bilinear).

VD19. **No interpolation between frames, no motion blur, no post effect.** The uploaded frame is drawn as is until the next frame (source only; the lightning flash of the title is the music's marker, audio/ui UA6, and applies only to the still picture).

VD20. **The title screen without a video.** When `doVideoEffects` is false, **or the video cannot be made or opened** (the library is missing, the file is missing, the open failed), the title screen draws its still pictures with the lightning overlay (boot-and-flow B33, audio/ui UA6, `QUESTIONS.md` `ui.boot.title.001`).
The option itself is not changed by a failed video (compat rule: no fix that makes a mod or data behave differently from vanilla). must match (the failure path is the stock's own: source only).

VD21. **A Lua video without the library, and with the option off.** With `doVideoEffects` true and no video (library missing, file missing, a failed open), `getVideo` returns **nil**; the unmodified rich text panel prints "Could not find video" in the log and leaves the video's place blank: the text below it stays where it would be.
With the option false the Lua draws the still twin `media/videos/<name>.png` instead (it exists for nine files only, VD1; with no twin nothing is drawn); no video is opened. must match. An extension that draws the twin when the option is true but the library is missing is **ours free** but needs a registry row (D###) first; the baseline is the stock's blank.

VD22. **Survival guide and challenge previews.** The survival guide's clip is chosen by the entry: `survival_guide/sg_<entry id>.bik` for an entry that has a sub-category; it plays in a 960 by 480 panel at its own size. The new game screen's mode video is `<mode name>.bik` (boot-and-flow B30: `Apocalypse`, `Outbreak`, `Rising`, `Extinction`, `Sandbox`, `Challenges`); each shipped
challenge's definition names its file (the four challenge files of VD1). The map demos are the `demoVideo` value of the map's info file (11 maps). Playing and layout are the Lua's; the engine's part is VD11 to VD21. must match (data and shipped Lua).

## Lua-visible API

`getVideo(filename, width, height)` returns a `VideoTexture` (a Texture with `getWidth()`, `getHeight()` equal to the sizes asked) or nil (VD21); `VideoTexture:RenderFrame()` (VD17); the Texture methods the panel uses. `Core.getInstance():getOptionDoVideoEffects()` and `setOptionDoVideoEffects(bool)` (option `doVideoEffects`, options file key of the same name).
`GameMode.<NAME>:getVideo()` returns `<name>.bik` (B30); `SurvivalGuideEntry:getVideo()` returns the clip path or the empty string; the map info table's `demoVideo`.

## Measurement plan for harness `ui_flow` (pairing decoded frames with stock pictures)

Probes (stock side, written for this task): `tests/oracle/ui/probes/V0_title_video.lua` (the title video, a picture every 0.25 to 0.5 s for 75 s) and `V1_preview_video.lua` (new game screen: open, wait, pick the second mode, pick the first again, a picture series after each; also writes the geometry rows).
Pairing tool: `tests/oracle/ui/video_pair.py RUN VIDEO --prefix P --mark M --region X,Y,W,H` (decodes the file with the system ffmpeg as a development reference only, shrinks the stock's pictures to the reference size, finds the best frame, fits frame against time). Run: `python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label X --script tests/oracle/ui/probes/V1_preview_video.lua --seconds 120`.

For ours the same probes run in `pzr --menu` (window-less or through `tools/parity/client_window/run_client.py`, never from the shell). Per video and per run the harness reports:

1. **Decode check** (no screen): for the 12 first frames and 12 frames spread over each of the title file, `Apocalypse.bik` (1920 by 672), one map demo (1920 by 1088) and one guide clip (960 by 480): our decoded frame against the ffmpeg frame at full size: mean absolute difference per channel; pass at 1.0 of 255 or better (expect near 0: both decode the same Bink 1 stream; a difference means the colour conversion or channel order is wrong, VD8).
2. **Geometry**: the preview's region (67, 26, 1145 by 396 in 1280 by 720; top 658 rows, VD15) and the title's 16:9 fit at 1280 by 720, 1920 by 1080 and 1000 by 800 (VD11) against the stock's pictures: mean absolute difference at most 3 of 255 outside the text (VD18).
3. **Pacing**: the pairing fit of the run: rate within 0.05 of the file's (59.945 against 60 and 29.932 against 29.970 measured), start frame at the first draw within 1, the loop period 30.0 s within the picture spacing, resume frames after a hide within 2 frames of where it stopped (VD14); the scene cut at frame 333 of `Apocalypse.bik` paired within one frame.
4. **Fallback**: library path pointed at a missing file: the title shows the still picture (B33's check), `getVideo` returns nil for a preview, no crash, one log line; with `doVideoEffects` false no library call is made.
5. **Silence**: with the player running, no audio device is opened (`PZR_AUDIO=nosound` and the run's audio trace shows no video calls) and the process holds no OpenAL handle (`/proc/<pid>/maps` shows no `libopenal`).
6. **Cost**: decode + copy time per frame over the whole title file (1800 frames) and `Apocalypse.bik`: mean, p99, max; report with what else ran on the machine (docs/plans/agent-queue.md note on Parsec).

Each run's validity: the stock run must show `doVideoEffects` true in the probe row; pictures older than the video's first draw are left out; a stock run in which the client was starved (frames missing in the log) is discarded.

## Black-box measurements, VID1, 2026-11-12

Owner decision 2026-11-12 (`docs/plans/agent-queue.md`, "Owner decision, 2026-11-12 (video)"): the open ABI facts of VD4 are settled by black-box calls on the install's own files. Method: the example `bink_probe` of `pz-video` looks up **only the seven public names of the VD4 table** with `dlopen` and `dlsym`
(`BinkSetSoundTrack`, `BinkOpen`, `BinkDoFrame`, `BinkCopyToBuffer`, `BinkNextFrame`, `BinkGoto`, `BinkClose`), calls them on the install's videos and prints what they answered; `tests/oracle/ui/video_blackbox.py` judges the pictures against an ffmpeg decode of the same frames (a development reference only) and
prints one row per fact. No symbol listing, disassembly, `strings` or reading of the library's bytes beyond `dlopen`, `dlsym` and the identity hash of VD2 was used. Run `video-blackbox-20261112T075121Z` (library: the pinned file, 262,400 bytes, SHA-256 of VD2; files: `title_screen_background.bik`, `Apocalypse.bik`, `Muldraugh.bik`, `guide_combat_2.bk2`,
one survival guide clip; output `.local/video-bb/matrix_run.txt`, not committed). All rows **measured**; each is a fact about this build's file.

| Row | What was called | Result |
|---|---|---|
| BB1 identity | size and SHA-256 of `natives/libBink2x64.so` | 262,400 bytes, the hash of VD2: the file the rows below were measured on |
| BB2 open failures | `BinkOpen` of a missing file; of `CDDA.bik.png` (a picture) | both give a null handle (no crash, nothing to close) |
| BB3 no setup call | `BinkOpen(title, 0)` as the first call of the process (no `BinkSetSoundTrack`, no memory or file hook) | opens; the block reads (1920, 1080, 1800 frames, frame 1, last decoded 4294967295 (none yet), 60, 1). **No initialisation or memory hook call is needed** (VD4's open question (g) answered) |
| BB4 sound-track bit | `BinkSetSoundTrack(0, NULL)` then `BinkOpen(title, 0x4000)` | opens with the same block as BB3. The loader uses this pair (VD9 (d)); BB3 and BB4 give the same pictures |
| BB5 surface values | `BinkCopyToBuffer(..., flags = 3, 4, 5, 6)` of frame 1 of the title, a 1920 by 1080 destination, pitch 7680 | **3 and 5 write blue, green, red, alpha in memory order; 4 and 6 write red, green, blue, alpha in memory order.** The alpha byte is **255 for every pixel** in all four (the files carry no alpha). Mean absolute difference to the ffmpeg frame: 0.813 of 255 in all four (the library's own YUV to RGB rounding: a constant colour offset, VD18). Our copy uses **4** (VD8 answered) |
| BB6 row order | the same copy, rows flipped against rows as written | the **top row is written first** at the destination's start (flipped: 9.4 of 255 against 0.81) |
| BB7 other surface values | flags 0, 1, 2, 7 | write nothing to a 32-bit buffer (the destination is left as it was); 8, 9, 10 write other layouts (not used) |
| BB8 copy-mode bits | `0x80000000 or 4`, `0x70000000 or 4` | the same bytes as 4 alone: the two published mode values change nothing for a whole-frame copy; not passed |
| BB9 results | `BinkDoFrame`, `BinkCopyToBuffer` | both answer **0** every time: 3,800 calls over 1,900 frames of the title, 691 of Apocalypse, the Bink 2 file; the result carries nothing the player uses (VD4 (a), (b) answered) |
| BB10 destination height | copy of Apocalypse (file 1920 by 672) with `destheight` 658, 100, 0 and 10000 into a 700-row buffer | **all 672 rows are written whatever `destheight` says**; nothing else is touched. A buffer shorter than the frame is overrun (a 658-row buffer corrupted the heap). The stock's 658-row preview (VD15) is therefore a crop done by the caller; ours copies the whole frame and cuts the top left (VD4 (d) answered) |
| BB11 negative pitch | copy with pitch -7680 and the destination at the last row | the process is killed (SIGSEGV): **never pass a negative pitch** |
| BB12 destination offset | `destx` 100, `desty` 20, pitch 8192 | the frame starts `desty` rows down and `destx` pixels (4 bytes each) right; the rest of the buffer is untouched |
| BB13 next at the end | `BinkNextFrame` at frame 1800 of 1800 | **wraps to frame 1 by itself** (last decoded stays 1800): no seek is needed to loop (`ui.video.loop.001` answered) |
| BB14 seek range | `BinkGoto` 0, 1801, 5000 | clamped to 1 and to the frame count (1800) |
| BB15 seek flags | `BinkGoto(frame, flags)` then decode and copy, against the ffmpeg frame `frame - 1` | **flags 0 gives the right picture** (frames 300, 900, 1500: 0.90, 0.84, 0.84 of 255); flags 2 also (1200: 0.92); **flags 1 gives a wrong picture** (40 of 255 at frames 300 and 777). The frame number is 1-based; after a seek the last decoded is the frame before. Only the first frame of the files is a key frame: a seek costs one decode a frame on the way (the title: frame 30 in 30 ms, 900 in 950 ms, 1799 in 1.9 s) (VD4 (f) answered) |
| BB16 skipping | `BinkNextFrame` eight times without a decode, then decode and copy, against eight frame by frame decodes | **the pictures differ** (largest difference 44 of 255): frames that are not decoded in order leave the picture wrong. A late clock is therefore met by decoding every frame on the way and copying only the last (VD13) |
| BB17 several handles | three opens (`Apocalypse` twice, the title); decode on each; close one | independent handles, the same file twice included; closing one leaves the others working (VD10 (b)) |
| BB18 Bink 2 | open, decode, copy of `guide_combat_2.bk2` | works like a Bink 1 file: block (1920, 1080, 432, ..., 60, 1), alpha 255, a picture of the survival guide's baseball scene (looked at); ffmpeg cannot read this file, so there is no pixel reference for it |
| BB19 cost | 1,900 frames of the title, 691 of Apocalypse, 432 of the Bink 2 file: decode + copy + next, one thread, on a machine with other work running (load average about 10) | the title: mean 1.8 ms, p99 2.3 ms, max 2.7 ms on a quiet run (4.1 ms, 24 ms, 83 ms in the loaded run of the matrix); Apocalypse 1.7 ms / 3.9 ms / 5.4 ms; the Bink 2 file 1.5 / 2.4 / 2.6; a 960 by 480 clip 0.47 ms. A decode alone is 1.1 ms (title). Well inside 16.7 ms (VD10 (c) answered) |
| BB20 threads and libraries | thread count of the process; `/proc/self/maps` | **the library starts one thread of its own at open and ends it at close** (1, 2, 2, 1 before open, after open, after decode, after close). No `libopenal`, `libpulse`, `libasound` or `libpipewire` is ever mapped |
| BB21 audio | `pactl list sink-inputs` before and during 2.5 s of decoding `Apocalypse.bik` (it has an audio stream) opened with flags 0 and no sound system, and with the sound-track bit | **no new audio stream** in either case (VD9 answered: flags 0 and no sound system is already silent; the sound-track pair is kept for its documented meaning) |

Findings the player is built on: the copy writes the whole frame, so the caller supplies a buffer of `width * height * 4` bytes and cuts the view (VD15); every frame between two shown frames is decoded; the loop is `BinkNextFrame` alone; the surface value is 4.

## Differences from our implementation (2026-11-12)

- Our decode check (`tests/oracle/ui/video_check.py`, the 12 first and 12 spread frames of each file at full size, against ffmpeg): title 0.926, Apocalypse 0.987, Apocalypse at the preview's 1920 by 658 view 0.990, the map demo `Muldraugh` (1920 by 1088 file, view 1920 by 1080) 0.991, a survival guide clip (`sg_activate_pvp.bik`) **1.066** of 255
  worst mean difference. The pass line of the measurement plan is 1.0; the guide clip is above it by the library's own colour conversion (a constant offset of +1.97 on green; after each frame's constant offset is taken out the worst difference is 0.58 to 0.68), and the stock's own pictures differ from ffmpeg by 1.3 (VD18). The decoded bytes are the library's; see `QUESTIONS.md` `ui.video.decode.001`.
- Real time (`tools/parity/ui_flow/window_video.py`, the real client on a private hidden display, 75 pictures over 29.6 s of the title): fit 60.008 frames per second against 60.0, median residual 1.0 frame; the simulated-clock checks of `tests/oracle/ui/video_flow_check.py` give the preview's fit 29.972 against 29.970, the first draw at frame 0, the scene cut at frame 333 within 0.7 of a tick, the resume after 8 s hidden at the frame it stopped, the title's geometry at three sizes (1.15 of 255) and the preview region (1.82 worst of 255).
- The new game screen's previews, the map demos and the guide clips play through `getVideo`; the title plays the video at the 16 to 9 fit (VD11) with the 250 ms fade; the still picture with the flash is drawn only when the option is off or the runtime is missing (deviation D247 is closed).
- **VD21 The videos play after every route back to the main menu (2026-11-17, owner report: "the videos are broken whenever you press tutorial and it goes back to the main menu / going to the main menu in general, it only works on first launch").** The tutorial button (the tutorial is not built, the Lua world is made again), the exit to the menu from a game, a `ResetLua` and the quit in a game all end in a menu whose Lua is made again with its own videos (the title video and the previews are opened anew, each with a picture number of the new world). The window must paint the new world's textures and must not reuse what it uploaded for the old world's picture with the same number. Gates: `crates/apps/client/tests/menu_return_video.rs` (tutorial, reset), `game_start.rs` `the_title_video_plays_after_a_game_was_left`, `crates/plugins/runtime/renderer/ui/tests/painter_textures.rs` (a live picture of other textures), and the window harness `tools/parity/client_window/menu_return_video_drawn.py`.
- Videos are looked up in the installed game only (D252); a gap in drawing of more than one second resumes where the video stopped (D251); `getVideo` answers nil while the option is off (D253).

## Open (QUESTIONS.md, `ui.video.*`)

Answered by the measurements above: `ui.video.abi.001` (BB3, BB5 to BB10, BB12 to BB15), `ui.video.audio.001` (BB4, BB21), `ui.video.loop.001` (BB13), `ui.video.blackbox.001` (decided by the owner, 2026-11-12), `ui.video.source.001` (decided by the owner: facts of the third-party header copies may be used, cited). Open: `ui.video.gap.001` (gaps of 0.2 to 4 s in the stock), `ui.video.version.001` (no public version call; the loader accepts the pinned hash and checks every open of any other file against the container header, VD3a), `ui.video.decode.001` (the pass line of the decode check).

## Public sources

- P1 Bink SDK header 1.5y (2003-09-23), as published in a public repository: `https://raw.githubusercontent.com/davidyj/starhome/master/trunk/code/server/sdk/External/BinkSDK/bink.h`: the information block's field comments, flag values, prototypes. Read for names, numbers and field order only; nothing of its text is copied.
- P2 Bink SDK header 1.0p (2000-06-26): `https://raw.githubusercontent.com/grayj/Jedi-Outcast/master/code/win32/bink.h`: the same prototypes, surface values 0 to 15 (32-bit surfaces 3 to 6), copy-mode values, an audio constant `0xffffffff` named for no sound whose use the header does not say.
- P3 `https://github.com/TheSuperHackers/bink-sdk-stub` (GPL-3.0 null library of the Windows Bink 1 interface: declarations of the calls used by a game).
- P4 MultimediaWiki, "RAD Game Tools Bink API", `https://wiki.multimedia.cx/index.php/RAD_Game_Tools_Bink_API` and `https://multimedia.cx/multimedia-api.txt`: the call order (set sound system, open, decode, next frame, close) and the first seven fields.
- P5 a public sample that reads a Bink 2 file through the 32-bit Bink 2 library: `https://gist.github.com/grechnik/35249daf34574e420404d5d1bdbcfe90` (sound track list set to nothing, open flags `0x4000` and `0x400`, fields 2 and 3 compared).
- P6 RAD's development history: `https://www.radgametools.com/bnkhist.htm` (Linux 64-bit support, Bink 2 release, thread safety by handle).
- P7 `https://www.radgametools.com/binksdk.htm` and `https://www.radgametools.com/bnkmain.htm` (platforms, Bink 1 and 2, standalone library, no callbacks, decode speed claims).
- P8 MultimediaWiki, "Bink Container", `https://wiki.multimedia.cx/index.php/Bik` (file header layout; checked against the install's 106 files).
- P9 MultimediaWiki, "Bink Video 2", `https://wiki.multimedia.cx/index.php/Bink_Video_2` (signatures `KB2a` to `KB2i` listed there; the install's `KB2n` is newer than that list).
