# Audio

Status: design, written 2026-11-04 by a spec writer / designer (Track C; class E not read). Facts are measured on the pinned build
(42.22, Steam build 26221929) with our own tools; beliefs are marked `unconfirmed`. Specs: [spec/audio/](../../spec/audio/)
([fmod-runtime](../../spec/audio/fmod-runtime.md), [banks-and-events](../../spec/audio/banks-and-events.md),
[lua-audio-api](../../spec/audio/lua-audio-api.md), [categories](../../spec/audio/categories.md), the call list
[fmod-api-subset.tsv](../../spec/audio/fmod-api-subset.tsv)). Legal reading: [legal-notes](../legal-notes.md), "FMOD (2026-11-04)".
Not legal advice.

New tree (2026-11-07, `docs/design/ecs.md` section 34): the crate is the plugin `crates/plugins/runtime/audio`. The trait, the backends and the loader are unchanged (`src/logic`, `src/backend`); the simulation posts sound requests to a mailbox and the Audio stage, last in the tick, plays them, moves the listeners and steps the backend.

## 1. Decision

**Use the FMOD libraries from the user's install, loaded at run time, for everything the game plays. SDL3 stays the window, input and
(fallback) output layer.** Nothing of FMOD is shipped or linked at build time.

Why not SDL3 alone (the owner's preference, "unless replicating FMOD is impossible or very hard"): it is impossible in practice.

- The game's sound is **4,620 events in five proprietary FMOD Studio banks (1.4 GB)**, with 214 buses, 17 VCAs, 12 snapshots and 43
  global parameters. An event is a small program (timelines, parameter automation, random containers, ducking, reverb sends). The banks'
  container format is not publicly documented, so reading it means reverse engineering a format and then re-implementing Studio's runtime
  (spec: [banks-and-events](../../spec/audio/banks-and-events.md)).
- The **music is one adaptive event** (`Music/Main`, 12 parameters, 670 MB bank). The **ambience is one looping event with 30 parameters**.
  Reverb and ducking live in the mix, not in the game's code.
- The loose `.ogg` and `.wav` files in the install are an older generation: only 16 of the 3,594 sound script names match one. A mixer over
  loose files plays almost nothing of the current game (section 8).
- FMOD's reverb, 3D falloff, occlusion filters, snapshots and event logic are exactly what the banks were authored for. Using the same
  runtime on the same banks makes parity a matter of **sending the same calls**, which the oracle can record (section 6).

The cost is a legal question (is calling the user's installed FMOD from our program within FMOD's licence?), which `legal-notes.md`
records with the risks and the questions for FMOD and The Indie Stone. The design keeps a clean exit: if the answer is no, the audio crate
runs on the fallback or stays silent, and nothing else changes.

## 2. What the install gives us (measured)

- FMOD **2.03.09, build 155273**, core (`libfmod.so`) and Studio (`libfmodstudio.so`), x86-64 Linux. The Studio library needs the core
  loaded first. Core exports every C function as `FMOD_x` and `FMOD5_x`; Studio only as `FMOD_Studio_x`.
- Header version 0x00020300 is accepted (major and minor must match).
- The five banks load in 240 to 325 ms with the no-sound output; all 4,620 events, 214 buses, 17 VCAs, 43 global parameters can be
  enumerated, and events can be started with 3D attributes and parameters in that mode (`tools/audio/fmod_probe.py`,
  `tools/audio/fmod_smoke.py`).
- The call subset a client needs is **159 functions** (58 core, 101 Studio), all present in the install:
  [fmod-api-subset.tsv](../../spec/audio/fmod-api-subset.tsv). The game's own bridge library (`libfmodintegration64.so`, JNI names, voice-chat
  processing) is not needed and not loaded.
- The silent output types (`no-sound` 2 and `no-sound non-real-time` 4) work with Studio. They give real event metadata and a real
  command stream with no sound device, which is what tests and agent runs use.

## 3. Where audio lives

**A new crate `pz-audio`** (depends on `pz-core` only), not `pz-platform`.

- The Lua API crate and the sim-facing code must call audio without linking the window library. `pz-platform` depends on SDL3; the dedicated server
  and every harness build `pz-lua-api` and must not.
- The FMOD loader is FFI: `unsafe` lives in `pz-audio`'s `fmod` module only (add `pz-audio` to the unsafe list in
  [conventions](../dev/conventions.md): "FFI and platform code").
- `pz-platform` keeps the window, input, gamepad and the **audio device** for the fallback (an SDL3 audio stream that pulls samples). The
  mixer that fills the samples is pure Rust in `pz-audio`; the platform calls it through a closure the client passes in. So `pz-audio` never
  names SDL3 and `pz-platform` never knows about events.
- The stand-in that existed (`AudioOutput`, `SilentAudio`, `LocalPlayerId` listeners in `platform/src/audio.rs`) moved to
  `pz-audio` as the `Silent` backend and its listener rules (done 2026-11-05, task A2). The listener is named by
  `pz_core::LocalPlayerId`, which `pz-audio` may use because it depends on `pz-core`.

Dependency rows to add with the crate (done by the implementer of task A2, with `cargo xtask check-deps`):

| Crate | May depend on |
|---|---|
| `pz-audio` | core (third party: `libloading` for dlopen, see section 5) |
| `pz-lua-api` | + `pz-audio` (trait and request types only) |
| `pz-client` | + `pz-audio` |
| `pz-platform` | unchanged (core, SDL3) |

The architecture rule "only the render crates, `pz-platform` and `pz-client` depend on wgpu, the window library or audio" becomes "... or
`pz-audio`, and `pz-lua-api` for its trait". The crate count in `AGENTS.md` goes up by one when the crate exists.

**Two meanings of "sound" stay apart.** *World noise* (what zombies and animals hear: `WorldSoundManager`, `addSound`, `AddWorldSound`,
`OnWorldSound`) is simulation, headless, on the server; it belongs to the zombie rules and never touches `pz-audio`. *Played audio* is
client presentation: a render-side concern like particles. Audio never writes sim state and the sim never waits on it.

## 4. The interface the rest of the program calls

One trait, `SoundBackend`, in `pz-audio`. Ids are our own generation-checked `SoundId(u64)`; the Lua `long` that
`playSound`/`playUISound` return is that id. Names below describe the capability; exact Rust names are the implementer's.

| Capability | Calls (all non-blocking: they queue) |
|---|---|
| Life cycle | `start(settings) -> BackendInfo` (backend kind, library version, counts), `update(frame)` once per client frame, `shutdown()` |
| Banks | `load_banks(paths)` at start (strings bank first), `event_exists(path)`, `event_info(path)` (3D, one-shot, length, parameter names) |
| Listeners | `set_listener_count(n)`, `set_listener(player, pose)`; one per local player (split screen, [extensions](../plans/extensions.md)) |
| Sounds | `play(event, placement, initial_parameters) -> SoundId` (placement: screen/2D, or world pose, or following an emitter), `stop(id, immediate or fade)`, `set_pose(id, pose)`, `set_parameter(id, name, value)`, `set_volume(id)`, `set_pitch(id)`, `set_timeline(id, ms)`, `key_off(id)`, `is_playing(id)` |
| Global state | `set_global(name, value)` (weather, time, season, zone, room, music) |
| Mix | `set_vca(handle, volume)`, `set_bus_volume(path, volume)`, `pause(bool)`, snapshots are ordinary `play` calls |
| Raw files | `play_stream(file, group, loop) -> SoundId`, `set_group_volume(group, v)` (loose music or radio files; the fallback's whole job) |

Above the trait, in `pz-audio` and also backend-independent:

- `SoundTable`: the sound scripts' view (name -> category, master, loop, clips with event or file, volume, pitch, distances), built by the client
  from the sound catalog of `pz-data-presentation` (`spec/data/sounds.md`) and handed in, so `pz-audio` needs no data crate.
- `Emitter`: the model of the Lua-visible emitter (position, owner kind, the ids it started, volume), which turns "play script sound `X` on this
  emitter" into a clip choice (uniformly at random, as the script spec says) plus `play` calls.
- Sound request vocabulary (`SoundRequest`) so the sim can queue "footstep of this character on this material" as an event in the client's
  presentation layer without naming audio calls.

### Backends

| Backend | Purpose | Notes |
|---|---|---|
| `Silent` | Default for unit tests, the dedicated server, the oracle runner, every tool | Accepts all calls, keeps listeners and ids, reports sensible `is_playing` (one-shots end after a fixed default time, loops run until stopped). Opens nothing |
| `Recording` | Tests and the engine side of `audio_trace` | `Silent` plus an ordered log of calls in the trace format (section 6) |
| `Fmod` with output `no-sound` / `no-sound non-real-time` | The `audio_banks` harness, event-existence checks, agent runs that need real metadata | Real library, no device. Non-real-time for tests |
| `Fmod` with the platform's output | Playing | Only when the owner's settings ask for it |
| `Fallback` | No usable FMOD | Section 8 |

## 5. The dynamic loader

In `audio/src/fmod/` (task A3):

1. **Find the files.** Directory from settings (`audio.fmod_dir`, default `<install>/natives`; the install path already comes from the settings
   file, never a constant). File names per platform: `libfmod.so` and `libfmodstudio.so` are verified; Windows and macOS names are **to verify**
   against a real install.
2. **Load order.** Core first by path (global visibility), then Studio by path. Use the third-party crate `libloading` (ISC licence; wraps dlopen and
   LoadLibrary; record it in `THIRD_PARTY_NOTICES.md` and the crate table of conventions when it is added). The alternative, our own
   `dlopen` through `libc`, is not worth the extra unsafe code.
3. **Declarations.** Our own `extern "C"` function types for the 159 functions and `repr(C)` structs (vector, 3D attributes, GUID, parameter
   id and description), written from the API reference and checked by `fmod_smoke.py` (the parameter description layout is confirmed by sane names
   and ranges for all 4,582 events with parameters). They are interface data; no vendor header is copied.
4. **Function table.** All symbols resolved at start: for each core function try `FMOD_` then `FMOD5_`. A missing symbol names itself in the error and the
   loader reports "unusable".
5. **Version gate.** Create a system with header 0x00020300 (refused by FMOD itself on a different major or minor), read the version, accept
   2.03.09 or a later 2.03 patch (record the banks' needed version when the format question is answered). Anything else: refuse, log, fall back.
6. **Output type before init.** No-sound modes are set through the Studio system's core system before Studio initialises.
7. **Threading.** One audio thread owns every FMOD handle and the function table; other threads send commands through a bounded queue (non-critical
   commands such as pose updates are coalesced or dropped when it is full; a counter records drops and is a harness validity check). The thread
   calls the Studio update once per frame (60 Hz). FMOD Studio mixes on its own threads. A failure or a panic in the audio thread turns the backend
   into `Silent`; it never stops the simulation. Handles never cross threads, so no `Send` claims on raw pointers.
8. **Unsafe.** Each `unsafe` block has a comment on why it is sound (pointer validity, handle ownership, null checks). A fake function table lets unit
   tests run with no library.
9. **Memory and cost.** Banks are loaded by header; sample data streams in on demand (measured: load 240 to 325 ms for 1.4 GB, so nothing is read in bulk).
   The bank files are mapped read-only and loaded in place (`Studio_System_LoadBankMemory`, point mode, D380; a file that cannot be mapped is loaded
   with `LoadBankFile`): the samples that the start-up asks for in the background (every event, as the stock does) are then not copied into the heap, which
   saved 311 MB at the menu (`docs/performance/memory.md`, MEM3). The mapping stays until the Studio system is released.
   Command buffer size and the instance cap per event need tuning under a zombie horde (open question).

## 6. Silence by default, and the oracle rules

Owner rule: agents never make noise on the real speakers ([oracle](../parity/oracle.md), "Audio must be silenced").

- **Library constructors are silent (`off`).** Every constructor used by tests and examples is silent; only the window client's start-up (`start_audio`) reads the setting, whose default is `auto`. The dedicated server has no audio.
- **Setting `audio.mode`**: `off`, `nosound` (real FMOD, silent output, non-real-time), `live`, `fallback`, `auto` (live if FMOD loads, else
  fallback, else off). The built-in default is `auto` (owner decision 2026-11-10: the player hears sound without writing anything down); `-nosound` (the stock's word, in front of `pzr`) is shorthand for `pzr --set audio.mode=nosound`. The environment variable `PZR_AUDIO` overrides the file, and **every
  tool, launcher, parity runner and agent entry point exports `PZR_AUDIO=nosound`** (or `off`). A launcher-side check (task A12) fails a run whose
  process tree has a client start without it. `live` is only reachable when `PZR_AUDIO` is unset or `live`, so a tool cannot reach a device by accident.
- **Probe tools** (`fmod_probe.py`, `fmod_smoke.py`) always select no-sound, give themselves a private runtime directory, an unreachable sound
  server address and the null sink, and never list or touch other applications' streams.
- **The stock client (oracle side)** is already silenced by the launcher rules (zero volumes in `options.ini`, no route to the sound server, a stream
  watch). Add a second guard in task A4: the call-trace interposer forces the no-sound output type, so the stock client is silent by
  construction even if the launcher is wrong. The existing stream watch stays.

### What audio parity is

The same banks and the same library run on both sides, so the mix is a function of the calls. **Parity is the sequence of FMOD-level commands**
(event path, start/stop, instance parameters, global parameters, 3D attributes, listener poses, VCA and bus volumes) per scenario, compared per
tick. Not waveforms (real-time mixing is not reproducible and nobody can check a PCM diff by ear). Exact for deterministic rules (a UI click
plays this event; a footstep on wood sets this material), statistical for random ones (ambient one-shots, clip choice inside an event: count per
minute per category over N seeds; draw order is never chased).

The trace format `pzr-audio-trace/1` (task A4 writes it into `docs/dev/tool-formats.md`): one JSON line per call with tick, time, function
(the 159-name vocabulary), instance number (a counter, not an address), event path or parameter name, values. Both the oracle interposer and the
`Recording` backend write it; a canonicaliser orders calls within a tick and maps instance numbers by first use.

**Validity checks of an audio oracle run** (a failed check discards the run, like every oracle run):

1. Output type recorded as no-sound; no sink input owned by the process tree (existing watch).
2. Library version in the trace equals 2.03.09 and five bank loads returned success.
3. The scenario's marker calls are present (for example a start-menu click for the `ui` scenario) and the scenario reached its last step.
4. Update count within 20 percent of the expected frames (a starved update thread skews timing).
5. No FMOD error result other than the documented, expected ones (event not found for unknown names is expected and is itself data).
6. Our side: dropped-command count 0.

### The call-trace interposer (task A4)

The stock client reaches core through the **public C names** (its bridge lists 366 `FMOD_*` core symbols as dynamic imports) and Studio mostly
through **C++-mangled names** (61 mangled Studio imports and one C one; read from the bridge's import table with `nm -D`, nothing disassembled). A small C shared library of our own, loaded with `LD_PRELOAD`, can define those same
symbols, log the call, and forward to the real function (`dlsym` with next-in-search order). It only observes the public interface; no part of
any library is disassembled. Risks to check first in task A4: the 61 mangled Studio methods must be matched one by one by their exact mangled names;
calls the bridge makes by virtual dispatch are invisible (Studio objects here are not virtual classes in the public API, so none is expected).

## 7. Bringing the game's categories up (order)

Detailed in [categories](../../spec/audio/categories.md). Order by what a player misses first, each with its own spec from traces, then a
driver and a harness slice: (1) UI clicks, (2) footsteps and foley, (3) zombie voices, thumps, bites, (4) weapons, (5) ambience and weather
(global parameters), (6) music director, (7) vehicles, (8) radio and televisions. Animals, objects (doors, generators), `Meta` events fit between
as data. The shipped Lua already does most of the calling for 1, 4 (item sounds), 8 and the object sounds; the engine does 2, 3, 5, 6, 7.

## 8. Fallback when there is no usable FMOD

Cases: another platform whose install has no FMOD for it (Android, iOS, consoles per [platforms](../plans/platforms.md), Windows on ARM, Linux
on ARM: the install's libraries are x86-64 Linux), a different FMOD version, a user who removes the libraries, or the owner refusing the
legal answer.

**What it is.** `Fallback` = a minimal software mixer in `pz-audio` (up to 32 voices, f32 stereo 48 kHz, gain, constant-power pan and distance
rolloff from the listener pose, resampling for pitch, loops, music cross-fade), decoders for the loose Ogg Vorbis and WAV files (Rust crates,
chosen by a measurement when the task starts: candidates `lewton` or `symphonia` for Ogg, `hound` for WAV), and the SDL3 audio stream in
`pz-platform` as the output device only. It has **no event system**: no banks, no parameters, no snapshots, no occlusion, no reverb.

**What it can play.** Only loose files: of 3,594 sound script names, **16** map by name to a loose file plus one script whose clip is a file
(`TutorialZombie`); the 39 loose music tracks (63 MB) could drive a plain music player. That is **99.5 percent of the game's sound names silent**
(3,577 of 3,594), no adaptive music, no ambience mix. It proves the output path and keeps Lua from erroring, and it is honest to call it
"mostly silent".

**Better routes for non-desktop targets** (all need the owner's and TIS's or FMOD's agreement, none is decided):
- *User-supplied FMOD for the platform*: the user obtains FMOD's runtime for their platform from FMOD under their own acceptance of its terms and
  points `audio.fmod_dir` at it. Our loader works unchanged; bank compatibility between platform builds of the same version is **unconfirmed**.
- *FMOD core with an SDL3 output plug-in*: the core library exports `System_RegisterOutput` and `System_SetOutputByPlugin`, so SDL3 can be the
  device while FMOD mixes, on a target where FMOD's own output is missing. Not exercised.
- *Our own FMOD under our own licence* (only after FMOD's answer; section 1 of the legal notes).

## 9. Ordered task list

Who edits which crate. Briefs follow the queue rules ([agent-queue](../plans/agent-queue.md)): timeouts on commands, kill own processes by exact PID,
silent runs, a dated roadmap entry each, the gates.

| # | Task | Role | Edits | Needs |
|---|---|---|---|---|
| A1 | Ask FMOD and The Indie Stone the questions of the legal notes (no code); owner decides whether to register a free FMOD licence for the project | owner / assistant | `docs/legal-notes.md` (record replies) | none |
| A2 | `pz-audio` skeleton: trait, ids, `Silent`, `Recording`, `SoundTable`, `Emitter`; move `AudioOutput`/`SilentAudio` from `pz-platform`; dependency rows | implementer | `audio/**` (new), `platform/src/audio.rs`, `Cargo.toml`, `xtask/src/allowed.rs`, `docs/design/architecture.md` crate table, `docs/dev/conventions.md` (unsafe list, crate table), `AGENTS.md` crate count | none |
| A3 | FMOD loader and `Fmod` backend (no-sound first); harness `audio_banks` (golden counts of `banks-and-events.md`, 3,403 of 3,439 script events resolve) | implementer | `audio/src/fmod/**`, `tools/parity/audio_banks/`, probe in `audio/examples/probe/` | A2 |
| A4 | Call-trace interposer and `pzr-audio-trace/1`; launcher integration (`PZR_AUDIO`, forced no-sound); first trace: a menu click | harness author | `tools/audio/trace_shim/` (C), `tools/oracle/**`, `docs/dev/tool-formats.md`, `docs/parity/oracle.md` | none (parallel with A2/A3) |
| A5 | One trace scenario and spec per category in the order of section 7 (ui, footsteps, zombies, weapons, ambience and weather, music, vehicles, radio); fill the rules in `spec/audio/categories.md` and split it | spec writer (reads class E only where a trace cannot answer) | `spec/audio/**`, `spec/ledger/audio.tsv`, `spec/PROVENANCE.md`, tests under `tests/oracle/audio/` | A4 |
| A6 | Lua sound surface: `getSoundManager()`, emitters on every object kind that has `getEmitter()`, `getFMODSoundBank()` and the `OnLoadSoundBanks` loader, ids, silent success for the rest; harness comparing the surface with `api_dump` names | implementer | `lua-api/**` (sound module) | A2, spec A5 for return values |
| A7 | Client wiring: backend from settings, audio thread, per-frame update, listeners for local players, pause and resume, settings `audio.*` in `pz-settings` | implementer | `client/**`, `settings/**` | A2, A3 |
| A8 | Options and volumes: where the game keeps its sound volumes, how they map to VCAs and buses (traces), pause-menu snapshots | spec writer then implementer | `spec/audio/options.md`, `client/**` | A4, A7 |
| A9 | Category drivers, one per spec of A5, each with a harness slice `audio_trace`: ui, footsteps, zombies, weapons, ambience/weather, music, vehicles, radio | implementer | `client/src/audio/**` (presentation layer), `tools/parity/audio_trace/` | A3, A5, A6, A7 |
| A10 | Fallback: mixer in `pz-audio`, SDL3 audio device in `pz-platform`, loose-file decoders, the 16-name map from the data; behind `audio.mode = fallback`; document the gap | implementer | `audio/src/mixer/**`, `platform/src/audio_device.rs`, `THIRD_PARTY_NOTICES.md` | A2 |
| A11 | Credit line and notices: FMOD credit text in the client's credits/about, `THIRD_PARTY_NOTICES.md` entry (FMOD not distributed, loaded from the install), README line | implementer | `client/**`, `THIRD_PARTY_NOTICES.md` | A1 reply (wording) |
| A12 | Silence check: fail a run that starts a client without `PZR_AUDIO`; a test that every launcher sets it | harness author | `tools/oracle/**`, `tools/protocol/**`, `xtask` | A4 |
| A13 | Version-port tooling: rerun `fmod_probe.py` on a new build, diff versions and counts (add to the version-port skill's list) | harness author | `docs/versioning.md`, `.claude/skills/version-port/` | none |

### Status (2026-11-05)

| # | Status | What exists |
|---|---|---|
| A1 | not started | |
| A2 | **done** | `audio` (`pz-audio`, crate 32): `SoundBackend` (`backend`), `SoundId` (never reused), `Pose`, `Silent`, `Recording` (typed call log), `EventCatalogue`, `SoundTable`, `Emitter`, `AudioMode`, `resolve_mode`, `open_backend`; `AudioOutput`/`SilentAudio` removed from `pz-platform`; rows in `xtask/src/allowed.rs` and the architecture table |
| A3 | **done** (no-sound first) | `fmod` module: `sys` (the only `unsafe`: declarations, the 159-function table, `libloading` lookup, safe wrappers), `engine` (the audio thread's work), `FmodBackend` (bounded queue, drop counters, failure turns it silent); `fake` function table for unit tests; harness `audio_banks` passes (5 banks, 4,620 events, 214 buses, 17 VCAs, 43 global parameters, 3,403 of 3,439 script events, every event's facts and parameters equal to the golden listing). **Live mode** (`audio.mode = live`) is built and never exercised: no run of this project opens a sound device. Not in the table's use yet: reverb zones, callbacks, listener masks, by-id parameters, banks from memory |
| A4 | **done** (2026-11-11) | `tools/audio/trace_shim/` (C shim, `build.py`, `api.tsv`), `tools/audio/trace_stock.py` (one command, N runs), `tools/audio/audio_trace.py` and `trace_summary.py` (format, validity, tables, canonical form), harness `audio_trace` (stock side; ours BLOCKED until A9), format `pzr-audio-trace/1` in `docs/dev/tool-formats.md`, section 6. First trace: the stock main menu (`ui_menu_click`). Preloading works: the bridge reaches FMOD through names the shim defines, so no Java agent is needed. Gaps: calls inside the libraries, FMOD callbacks into the client and every audio path that does not go through FMOD (the menu video's sound) |
| A9 (interface slice U6+U7-A) | **done for the menu** (2026-11-11) | The trace writer at the FMOD call layer (`backend/fmod/sys/trace/`, `PZR_AUDIO_TRACE_FILE`), the start-up in the stock's order and numbers, the four game banks, the music instance with its marker callback, instances released when seen stopped, the pause of the in-game bus, the sound table read from the sound scripts, the option setters that move the volume handles, `InterfaceAudio` in `pz-lua-api` (the menu and the probes), `pz-client` with no command (the menu) with sound, `run_ours.py` and `compare.py` (boot, commands per phase, lives, start delays). World scenarios are blocked until a world starts; see the roadmap log of 2026-11-11 |
| A5, A8, A10, A13 | not started | |
| A6 | **done** (2026-11-05; the unmeasured returns are stand-ins) | `pz-lua-api` `sim_api/sound/`: `SoundHost` (backend as a `SharedBackend` trait object, sound table, emitters, voice and footstep tables, mix numbers), classes `SoundManager`, `FMODSoundEmitter`, `CharacterSoundEmitter` (`getEmitter()` on characters), `FMODSoundBank`, `DummySoundBank`, `GameSounds`, `GameSound`, `AmbientStreamManager`, `FMODAudio`, 13 of the 23 sound globals, and `run_sound_bank_loader` (calls the shipped `doLoadSoundbanks`: 14 voices and 2 footstep sets, no Lua error). Harness `lua_audio_surface`: 21 classes, 23 globals and 6 events equal by name, 150 of the 284 public signatures of the 13 classes implemented by hand, 0 differences. Not built: `FMODDebugEventPlayer` (18), `WorldSoundManager` (25) and `ZomboidRadio` (42) (simulation and radio rules, S5), the music configuration classes (21), `GameSoundClip` and `getRandomClip`, `addParameter`/`setParameterValue` with a description object. The stand-ins are listed in [agent-queue](../plans/agent-queue.md), "Waiting for A5" |
| A7 | **done** (2026-11-05) | `pz-settings` `audio` module (`[audio]` table, `audio.mode`, `audio.fmod_dir`, `audio.master_volume`, `--set audio.mode=nosound`, `explain`); `pz-client` `audio` module: the backend chosen in one place (`audio_choice`: settings, then `PZR_AUDIO`, which wins), started with the client (banks loaded when the backend is FMOD), per-frame update with the elapsed time, a listener for the first local player at the camera, pause on focus loss and resume on focus gain, shutdown on a helper thread with a 5 s limit (a stuck FMOD call is left behind, the client exits). `SoundBackend` is now `Send`. The run report gains the audio mode, backend and notes |
| A11 | **done** (2026-11-05) | `client/src/credits.rs`: the line "FMOD Studio by Firelight Technologies Pty Ltd", printed by `--credits` and once at start when FMOD runs (the client has no About screen yet; the screen shows `credit_lines()` when it comes); `THIRD_PARTY_NOTICES.md` entry (FMOD used from the install, not distributed). The wording still waits for the reply to A1 |
| A12 | **done** (2026-11-05) | `tools/audio/silence.py` (`require_silent_audio`, `silent_client_env`; `client_window` calls it before every client start and exports `PZR_AUDIO=nosound`), `cargo xtask check-silence` (a file under `tools/` that starts `pz-client` without `PZR_AUDIO`, or the stock game without `silent_audio_env`, or loses the `pactl` stream watch in `capture.py`, fails), tests `tests/test_audio_silence.py`. The existing stream watch is untouched |

Deviations from section 4 as written (names are the implementer's): `start(settings)` is the function `open_backend(&AudioSettings)` (the
backend is ready when it exists); `Placement` has two cases (screen, world pose), because following an emitter is the `Emitter`
model's job (it calls `set_pose`); `update` takes the elapsed milliseconds (the silent clock uses it); the listener count and the
master volume are trait calls (`set_listener_count`, `set_master_volume`, which the old stand-in had). The queue never blocks the
client for long: a request that must not be lost waits at most 50 ms for room, a pose update is dropped at once when the queue is
full, and both are counted (`FmodStats::dropped_commands`, a harness validity check). After start, the active output type is read
back and a no-sound request that was not honoured is refused, so it cannot end up on a device.

Deviations of A6 and A7 from the text above: the settings default for `audio.mode` is `off`, not `auto` as section 6 first said (owner rule: the
client never makes sound unless the settings say so; `live` and `auto` need an explicit setting); the audio settings are a `[audio]` table of the settings
file and `audio.*` pairs of the command line, outside the switch tree; the client reads the settings file named by `--settings` (there is no default
location yet); `SoundBackend` requires `Send` so the client can shut a stuck backend down from a helper thread; `pz_audio::bank_paths` and
`natives_folder` say where the banks and libraries are in an install.

A2, A4 and A1 can start at once. A3 follows A2. Nothing in A5 to A9 may be implemented as a rule before its trace and spec exist.

## 10. Risks

1. **Licence** (highest): section "FMOD (2026-11-04)" of [legal-notes](../legal-notes.md). The text we have is attribution only; the grant terms we read are an
   older public copy; the current terms could not be read (script-rendered pages). The "not part of a game engine" clause of that copy is a real risk for a
   program that is an engine.
2. **Version drift**: a game update can change the FMOD build; the loader's version gate and A13 catch it. The pinned install is the only one inspected.
3. **Platform coverage**: only an x86-64 Linux install exists here; Windows and macOS file names and the Studio build on them are unverified.
4. **Bank compatibility** with any FMOD other than the one in the install (a user-supplied runtime): unconfirmed.
5. **Interposer feasibility** (A4): mangled-name interposition needs a run to confirm; if it fails, the fallback for observation is to run the stock
   client with FMOD's own command capture (the Studio library exports start and stop capture; a game-side hook is needed to call them: not available
   without a mod), or to measure from the Lua side and the data.
6. **Occlusion and room parameters** need world data (walls, rooms) from the sim; their exact rules are open (`audio.occlusion.001`).
7. **Load**: thousands of voiced zombies and one-shots per second against the Studio command buffer and instance limits; tune under A9.
8. **Quality of the fallback**: nearly silent by design; set expectations in the README.

## 11. Open questions (also in `spec/QUESTIONS.md`)

- Is calling the user's installed FMOD from our program within FMOD's and TIS's terms, and does the "game engine or tool set" clause bite?
- Windows and macOS library names, and whether the Studio build there is also 2.03.09.
- Can the stock client's FMOD calls be intercepted by preloading (Studio C++ names)?
- Radio bank: ten events without a path: how does the game address them (identifier)?
- Why the main bank holds 158 `Remote` events beside the multiplayer bank's 272.
- Which VCA each option moves; what the user volume file holds; whether `Mix_Master` is ever set.
- How `Occlusion`, `RoomSize`, wall distances and `Inside` are computed.
- Instance caps: is `maxInstancesPerEmitter` enforced by the game or by the event?

## Lists the audio pass starts from

- The animation events of the player's action nodes (eat, drink, pills, read, equip, wear, build, reload, smoke and the rest; 79 nodes, event name, node, time, sound parameter): [audio-pass-action-events](../parity/audio-pass-action-events.md), written 2026-11-16 by the ANIM-HELD implementer. Our animation plugin announces every such event on the `FiredEvents` handoff; nothing plays them yet, and the running action's Lua `animEvent` does not receive them yet (QUESTIONS `sim.action.anim.events.deliver.001`).
