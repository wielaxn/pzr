# Mods

## Supported

- **Lua mods**, including Steam Workshop mods, load from the user's mod folders and run on the Lua runtime
  ([lua](lua.md)). Compatibility depends on API coverage; mods that call the original's internals beyond the
  exposed API will not work.

## Not supported

- **Java mods**, including mods that need an agent or framework to patch game classes. They depend on the
  original's JVM internals, which do not exist here.

## Later (not designed)

- Wasm mods (owner, 2026-11-12: not native Rust) as a second mod format, only for features Lua cannot make; not vanilla compatible and said so in the mod info, like Lua mods that break saves. Design: [wasm-mods](wasm-mods.md).
- Do not start this until the Lua path works. A wasm mod API should be built on the same engine API that the
  Lua bindings use.
- Options for Rust-side plugins (compiled in, C ABI, WASM, Lua only) and the plugin API a mod would use: [ecs](ecs.md), section 13 (research, not a decision).

## Mod shaders (measured 2026-11-04, not yet designed)

Some Lua mods ship their own shader files, so the renderer may have to load shaders from mods and not only from the game.
Facts from the owner's Workshop folder (233 items):

- Four items contain a `media/shaders` folder: a vehicle library (`damnlib`, 27 files), a "clear glass and static interiors" vehicle
  mod (`OmennVanillaClearGlass`, 28 files, which is very likely the car-window mod the owner remembers), a wind-sway mod (4 files) and
  the optimisation mod used as a reference (47 files). The files are GLSL vertex and fragment shaders (`.vert`, `.frag`, version 110,
  with an include directive for shared code and the lighting uniforms the vehicle path supplies).
- Mods choose a shader by name in their model scripts (`shader = <name>`). The most used names in the Workshop scripts are the library's
  vehicle, wheel and no-reflection shaders, then the game's own `vehiclewheel`, `door` and `vehicle_multiuv` ones; the clear-glass mod
  adds its own `vehicle_multiuv_ovcg` and `ovcg_fixetex`, and also overrides a game shader by file name.
- Only three Lua files in the whole Workshop folder mention shaders, so the glass look is done by shader files plus script names, not
  by a Lua hack.

Compatibility cost (measured 2026-11-04 on 17 mod shader files and in the `naga` 30.0.1 sources in the local cargo registry):

- The mod shaders are old OpenGL: 9 files say `#version 120`, 7 say `330`, 1 says `110`. They use `varying`, `attribute`, `texture2D`, and
  the fixed-function names `gl_Vertex`, `gl_Normal`, `gl_MultiTexCoord`, `gl_ModelViewMatrix`, `gl_ModelViewProjectionMatrix`,
  `gl_FragColor`, `gl_FragDepth`, `gl_FragCoord`, `gl_TexCoord`. They also use include directives (`util/math`, `util/SphereMap`,
  `util/dommat4`, `vehicle_common.frag`) that resolve to files of the game's own shader folder.
- `naga`'s GLSL reader (`glsl-in`, an optional feature that `wgpu` does not switch on by default) accepts only versions 440, 450 and 460
  (440 partly) and has none of the fixed-function names. So it cannot read these files as they are. A small rewrite step before it is
  needed: resolve includes, rewrite `varying`/`attribute`/`texture2D`/`gl_FragColor` into the modern forms, and replace each
  fixed-function name by a uniform or an input that our model pass fills in. The game does a similar rewrite itself for old GL.
- Verdict: not hard for this set (a text rewrite of a short list of names, plus a uniform layout), but it is a real piece of work, and
  the harder half is not the shader text: it is giving the shader the same inputs the game does (light uniforms, tint, alpha, the model
  matrices, which texture unit holds what). That input contract must be measured and specced; shader text alone does not define it.
- Scope check: 4 of 233 items, all vehicle or wind, about 1.7 percent of the Workshop folder, though the vehicle library behind
  `damnlib` is used by many vehicle mods (about 15,000 script lines name its shaders). Low priority for the first release; design the
  model path so the shader is replaceable by name.

Consequences, to confirm before designing:

1. The vehicle model path needs a shader loader: GLSL (version 110) from the game folder and from mods, found by name, with the
   include directive. Our renderer is wgpu with WGSL, so GLSL must be translated at load time. `naga` (already inside `wgpu`) reads GLSL
   and writes WGSL, so it is the likely tool, to be added as a direct dependency (entry in `THIRD_PARTY_NOTICES.md`) if needed.
2. Whether mods may override a game shader by file name and how the game resolves a name (mod folder before game folder) is not
   measured. The uniforms and varyings a mod shader may rely on are an API surface: list them from the game's own shader files (data) and
   from the mods, as a spec.
3. Which vehicle look the clear-glass mod changes (transparent glass, visible interior and occupants) must be measured with the oracle
   under that mod, since the look is the parity target for mod users.

## Measured on the owner's Workshop set (2026-11-05)

[load-rules](../../spec/mods/load-rules.md): of 233 installed items (288 mod folders), 251 mods load on the stock dedicated server, 21 are
unavailable (version window or missing dependency), 1 stops the stock server at world start, 13 folders are not found (Build 41 layout or no
`mod.info`); 206 of 233 items load at least one mod. Real mods almost never replace a shipped Lua file (1 of 1,425) and ship Java in 10 folders.
The baseline for our runtime is `.local/golden/mods_load/mods.tsv` (harness `mods_load_baseline`, backlog HB-06, compat run HB-50).

## Rules

- Mods are read from the user's folders at runtime. Nothing from a mod is committed here.
- Workshop mods used in tests are listed by Workshop id in `tests/mods.toml`, never copied into the repository.

## Rust mods tried (2026-11-07)

Placeholder Rust mods written against the public API only, tested in the integrated simulation: [ecs](ecs.md) section 41 (what a Rust mod can replace, order and read, the plans it must be refused, the private-API gaps and the systems too coarse to replace a single rule).
