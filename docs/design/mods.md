# Mods

## Supported

- **Lua mods**, including Steam Workshop mods, load from the user's mod folders and run on the Lua runtime
  ([lua](lua.md)). Compatibility depends on API coverage; mods that call the original's internals beyond the
  exposed API will not work.

## Not supported

- **Java mods**, including mods that need an agent or framework to patch game classes. They depend on the
  original's JVM internals, which do not exist here.

## Later (not designed)

- Native Rust mods as a second mod format, compiled when the player chooses. Open questions: sandboxing (WASM
  versus approved native code), the mod API shape, how a mod declares engine-version compatibility.
- Do not start this until the Lua path works. A Rust mod API should be built on the same engine API that the
  Lua bindings use.

## Rules

- Mods are read from the user's folders at runtime. Nothing from a mod is committed here.
- Workshop mods used in tests are listed by Workshop id in `tests/mods.toml`, never copied into the repository.
