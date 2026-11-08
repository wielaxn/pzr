# Harness audio_banks

Exact-tier check that the engine's own FMOD loader (`pz-audio`, `Fmod` backend, tasks A2 and A3 of
[audio](../../../docs/design/audio.md)) sees the five sound banks of the install the way the spec writer's probe did. Ledger rows
`audio.fmod.version.001`, `audio.fmod.load.001`, `audio.fmod.api.001`, `audio.fmod.silent.001`, `audio.banks.counts.001`,
`audio.banks.script-link.001`; specs [fmod-runtime](../../../spec/audio/fmod-runtime.md) and
[banks-and-events](../../../spec/audio/banks-and-events.md).

```
engine:  python3 tools/parity/audio_banks/run_probe.py [--install DIR] [--out FILE]
compare: python3 tools/parity/audio_banks/compare.py [--engine FILE] [--golden FILE] [--show N]
check:   python3 tools/parity/audio_banks/compare.py --self-test
runner:  python3 tools/parity.py run audio_banks
```

## What it does

`run_probe.py` lists the distinct event names of the install's sound scripts, then runs `crates/plugins/runtime/audio/examples/banks_probe`,
which opens `natives/libfmod.so` and `natives/libfmodstudio.so` of the install at run time (core first), checks the version,
starts the system with the **no-sound, non-real-time output** (no sound device is opened; the example ignores `PZR_AUDIO` and
always asks for this output), loads the five banks (strings bank first) and writes JSON lines: a summary, one line per event
(facts and parameters), per bus, per VCA and per global parameter, the script-name resolution, and a short silent play-through.
`compare.py` sets them against the golden listing `.local/golden/audio/fmod_probe_events.json` (made by
`tools/audio/fmod_probe.py --with-events`, not committed) and against the constants of the spec.

| Check | Requirement |
|---|---|
| library | 2.03.09, build 155273, output no-sound non-real-time, 5 banks loaded without error |
| counts | 5 banks, 4,620 events (12 snapshots, 10 without a path), 214 buses, 17 VCAs, 4,968 strings, 43 global parameters; each equal to the golden listing and to the spec |
| events | the same set of paths (4,606), and for each: 3D, one-shot, snapshot, stream, sustain point, length, hearing range and the parameter list (name, kind, flags, range, default) equal to the golden |
| mix | bus paths, VCA paths and the global parameters in order |
| script names | 3,439 distinct `event` names of the sound scripts, 3,403 resolve with the `event:/` prefix, the 36 others are absent from the golden paths too |
| play-through | one UI click started, a VCA and a global parameter set, five updates, stopped: 0 dropped commands, 0 command errors, 0 unknown events |

BLOCKED (exit 3 of compare.py) when `.local/config.toml`, the install's `natives/` libraries or bank files, or the golden listing
are missing.

## Silence

The probe runs with `PZR_AUDIO=nosound`, a private empty `XDG_RUNTIME_DIR`, an unreachable `PULSE_SERVER`, the null sink and the
dummy SDL audio driver, and never lists or touches other programs' audio streams ([oracle](../../../docs/parity/oracle.md),
"Audio must be silenced").

Not covered here (tasks A4 to A9): the call trace of the stock client, the Lua sound surface, the category drivers.
