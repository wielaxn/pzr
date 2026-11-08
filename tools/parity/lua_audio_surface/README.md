# Harness lua_audio_surface

Exact-tier harness for the Lua-visible sound surface (spec `spec/audio/lua-audio-api.md`; ledger rows `audio.lua.surface.001`,
`audio.lua.soundbank.001`). Roadmap step 8.1, task A6 of `docs/design/audio.md`.

**Golden.** The `api_dump` oracle scenario (names; the same two valid runs as `lua_api_surface`) and the `api_signatures` run
(public method lists). No new oracle run is needed.

**Engine side.** `cargo run -p pz-lua-api --release --example lua_audio_probe` installs the surface list with the sim API's
hand-written sound classes over it, boots the install's shipped Lua over the silent recording backend (a `Recording`
backend: no library, no device), runs the sound bank loader, and writes `{engine_out}/lua_audio_surface.jsonl`: the surface
lines of `lua_api_surface`, one `implemented` line per hand-written class (its overloads), and one `loader` line.

**Compared** (`compare.py`, the report style of `lua_api_surface`, its name comparison is reused):

- the 21 sound classes (the 13 of the signature run plus the emitter, ambient and handle family) exist with the oracle's method
  names and class-table member names; the 23 sound global functions with their origin; the 6 events;
- every signature the engine implements by hand for one of the 13 classes is one the oracle's class has (the number
  implemented of the 284 public ones is printed; the rest are placeholders that log "not implemented");
- the shipped Lua's sound bank loader leaves 14 voices and 2 footstep sets and raises no Lua error.

Not compared here because they are bridge-wide and belong to `lua_api_surface`: metatable keys (QUESTIONS
`lua.bridge.metakeys.001`), class-table members that are Java values, and `getClass` in a method list.

```
python3 tools/parity.py run lua_audio_surface
python3 tools/parity/lua_audio_surface/compare.py --golden .local/golden/api_dump/<run>   # after the probe
python3 tools/parity/lua_audio_surface/compare.py --self-test
```

Exit status 0 equal, 1 differences, 2 bad golden, 3 blocked (no golden run, or no engine file). The loader line is skipped (not a
difference) when the install's Lua was not booted. What the calls do (ids, play, stop, volume, position, parameters) is
tested in `crates/plugins/runtime/lua/tests/sound_api.rs`.
