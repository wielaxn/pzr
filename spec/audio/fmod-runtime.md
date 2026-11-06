# The installed FMOD libraries: version, loading and the call subset

Ledger ids: audio.fmod.version.001, audio.fmod.load.001, audio.fmod.api.001, audio.fmod.silent.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer on Track C. Class E (decompiled source) was not read. Everything here was measured on the pinned install
with our own tools `tools/audio/fmod_probe.py` and `tools/audio/fmod_smoke.py` (ctypes declarations written from FMOD's public API
reference; the output type is always the no-sound one, so nothing reaches a sound device). Results sit under `.local/golden/audio/`
(not committed). Design that uses this spec: [audio](../../docs/design/audio.md). Provenance entry: `spec/PROVENANCE.md`.

## What the install holds

| File (in `natives/`) | Size (bytes) | What | Needed by us |
|---|---|---|---|
| `libfmod.so` | 1,689,856 | FMOD core (the mixer, sounds, channels, groups, reverb); soname `libfmod.so.14` | yes |
| `libfmodstudio.so` | 1,625,336 | FMOD Studio (banks, events, parameters, snapshots, buses, VCAs); soname `libfmodstudio.so.14`; needs `libfmod.so.14` | yes |
| `libfmodintegration64.so` | 599,296 | The game's own Java-to-FMOD bridge (exports are JNI names); carries voice-chat audio processing. Not FMOD's | no |

The two FMOD libraries are Linux x86-64 only in this install. SHA-256 (first 8 hex digits): `libfmod.so` c4495645,
`libfmodstudio.so` d2d45d33. A Windows or macOS install has not been inspected; the file names there are to verify.

## V1. Version

Measured by calling the core version function on a freshly created system: **2.03.09, build 155273** (raw value 0x00020309).
The system-create call accepts header version 0x00020300 (the check compares major and minor and ignores the patch: 0x00020200,
0x00020400 and 0x00030000 returned the header-mismatch result 20). The version function takes two outputs (version, build number).
The Studio layer reports through the same core system. The game's bridge was built against the same line (its `.so` imports the
public C names of core and the C++ names of Studio, and the loader resolves it against `libfmod.so.14`).

## L1. Loading

1. Load `libfmod.so` first, by path, with global symbol visibility. Then load `libfmodstudio.so` by path. The install has no file
   called `libfmod.so.14`, so Studio only resolves its dependency because the core library is already loaded under that soname (measured:
   it loads this way; a plain load of Studio first would fail to find the soname).
2. The core library exports every C function twice, as `FMOD_<Name>` and as `FMOD5_<Name>` (384 each), plus 16 `FMOD_OS_*` helpers and
   328 C++-mangled names. Studio exports 192 C functions, only as `FMOD_Studio_<Name>`, plus about 207 mangled C++ names. A loader tries the
   `FMOD_` name first and the `FMOD5_` name second for core functions (another build of the line may export only one scheme).
3. Header version for both create calls: take the pinned line (0x00020300). A build whose version function reports another major or
   minor is refused with a message, and audio falls back (design, "Fallback").
4. Setting the output type must come before initialising. For Studio: create the Studio system, get its core system, set the output
   type on that, then initialise Studio. Setting it after initialisation is not possible.

## S1. Silent modes (measured)

| Output type | Value | Behaviour measured |
|---|---|---|
| no-sound | 2 | Initialisation 1.4 ms; all events start; states move to "starting" and later; no device opened. Real-time pacing. |
| no-sound, non-real-time | 4 | Same, mixer runs as fast as updates are called. Use this in tests. |

Both were accepted by the Studio system on the core system obtained before initialisation. The probe also sets a private runtime
directory, an unreachable pulse server and the null sink in its environment as a second guard ([oracle](../../docs/parity/oracle.md),
"Audio must be silenced").

## B1. Banks load (measured)

Loading the five banks of `media/sound/banks/` (strings bank first) takes 240 to 325 ms with the no-sound output (the files are 1.4 GB,
the load is by header and does not read the sample data); every load returns success. Samples for an event load asynchronously: after
one update an event that was just started is still in the "starting" state.

## A1. The call subset

`spec/audio/fmod-api-subset.tsv` lists the **159** functions a game client needs (58 core, 101 Studio), grouped, with arguments in
the documented order in our own words and the use of each. All 159 exist in the install (checked with `nm -D --defined-only` against
the two libraries; the table has a column for it; 0 missing). They were written from FMOD's public API reference and from the
measured behaviour; no header was copied. The subset covers: system create, output, init and update; Studio system, bank load,
event lookup by path and by id, instances, 3D attributes, listeners (one per local player), parameters by name and by id, global
parameters, snapshots (they are events), bus and VCA volume, reverb sends; raw sounds and streams on channel groups (loose music
and radio files); the per-frame update.

Exercised by `fmod_smoke.py` with result 0 (success) unless noted: create, set output, initialise, load five banks, flush, set
listeners, set listener attributes, look up three events by path, create instances, set 3D attributes, set a parameter by name (the
event lacked that parameter for one of the three: result 74, "event not found", which is the right answer for a missing parameter),
start, update, read playback state, release; start a snapshot; get a VCA and a bus by path, set and read back a VCA volume (0.25 read
back as 0.25) and set a bus volume; set and read back a global parameter (0.75 read back as 0.75); create a channel group, stream the
loose file `media/music/theme2.ogg` (93,000 ms long) into it at half volume, see it playing after five updates, stop it, release the
sound; 60 updates averaged under 0.001 ms with a handful of events alive.

Not exercised (listed in the table because the game's features need them, to test with the first implementation): per-instance callbacks,
`EventInstance_SetListenerMask` for split screen, command-buffer settings, `System_SetFileSystem` and `System_AttachFileSystem` (also
exported: a way to read banks and loose files through our virtual file layer), `System_RegisterOutput` and `System_SetOutputByPlugin`
(also exported: SDL3 could be the output device while FMOD mixes, for targets where FMOD has no native output).

## Not specified here

Which events the game starts and when (see [categories](categories.md)); the options file volumes and their VCAs; voice chat (the
game's bridge library; out of scope); bank format (not read by us, see the design).
