# Third-party notices

Third-party code the workspace links, with its licence (from each crate's `Cargo.toml`), the crate that uses it and
why. Every licence here is permissive. Before any release the licence texts must be shipped with binaries
(docs/clean-room.md, "Before anything goes public", step 5). Tools such as Python's Pillow, used only by harness
scripts on a developer machine, are not linked and are not listed.

The table was last checked on 2026-11-03 with `cargo tree -p pz-assets -e normal,dev`; the wgpu rows (added the same day with the first renderer slice) come from `cargo tree -p pz-render-vanilla -p pz-render-shared -e normal --target x86_64-unknown-linux-gnu`. The sdl3 rows (and the build-time pkg-config and vcpkg rows) were added 2026-11-04 from `cargo tree -p pz-platform -e normal,build --target x86_64-unknown-linux-gnu`; sdl3 also has macOS-only dependencies (`objc2`) that Linux builds do not link. The hecs and spin rows (and the hecs mention on foldhash and hashbrown) were added 2026-11-03 from `cargo tree -p pz-entities -e normal`. The rayon rows were added 2026-11-04 from `cargo tree -p pz-entities -e normal,dev`. Crates used only by
`xtask` and the spikes are not listed yet.

## FMOD (not distributed, not linked)

FMOD Studio by Firelight Technologies Pty Ltd. The client plays sound through the FMOD core and Studio libraries (2.03.09) that are already in the user's own
Project Zomboid install. They are loaded at run time from that install through our own function declarations (`pz-audio`, `fmod::sys`); nothing of FMOD is
shipped with this project, linked at build time or copied into the repository, and no FMOD header is used. The credit line above is shown by the client
(`pz-client --credits`, and once at start while FMOD runs) and belongs in any credits screen. Whether this use needs its own FMOD licence is an open question
recorded in `docs/legal-notes.md` ("FMOD (2026-11-04)"); the wording of the credit follows the installed game's own credit text and FMOD's attribution rule and
is to be confirmed with FMOD's current terms. The client can run with no FMOD at all (`audio.mode = off`, the default).

## Dependencies of the program (used directly by `pz-*` crates)

These are linked into the engine, the client or the server, and ship with them. Sorted by the first workspace crate that uses each. A row can also be used as a dev-dependency by other crates (said in the "Used by" column); it still ships.

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| png | 0.18.1 | MIT OR Apache-2.0 | pz-assets, pz-render-shared | PNG decoding of texture pack pages and depth pictures (spec texture-packs.md D1, D2; draw-order.md D1); the offscreen render writes its picture with the same crate's encoder |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | pz-core (`hash::sha256_hex`, the one hash helper), pz-render-shared (own copy until the render crates switch to pz-core) | pixel hashes in the harness output (pz-assets probe through pz-core); the offscreen render hashes its own PNG for the sidecar; pz-erosion checks the SHA-256 fingerprint of the draw table file (spec erosion.md, Constants) through pz-core |
| hecs | 0.11.2 (pinned with `=`) | MIT OR Apache-2.0 | pz-entities (old tree), pz-entities (new tree, `crates/core`) | the component store behind the entity facade (architecture "Simulation storage"; spike `docs/plans/spikes/entity-store.md`); in the new tree the `hecs::World` that the scheduler core (BUSL-1.1, `crates/core`) uses directly as its storage (ecs.md section 24). hecs is not part of the Licensed Work and keeps its own licence. No other crate depends on it |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | pz-probe-kit (`ordered` and `files`, dev-only crate), pz-lua-api (the probe lines and the boot report), pz-save (golden round trip test, dev-dependency only), pz-actors and pz-items (oracle case runners `tests/sim_cases`, dev-dependency only), pz-settings (tests, dev-dependency only), pz-protocol (`protocol_probe` example, dev-dependency only), pz-erosion (`erosion_probe` example, dev-dependency only), pz-data-models (the stock-install test reads the golden survey, dev-dependency only), pz-audio (`banks_probe` example, dev-dependency only), pz-render-shared, pz-render-vanilla (example), pz-client (the run report of the smoke test) | reads `datagrams.jsonl` and writes the harness report; reads scene files and writes render sidecars |
| glam | 0.34.3 (pinned with `=`, `default-features = false`, feature `std`) | MIT OR Apache-2.0 | pz-skeleton (public API: `Vec3`, `Quat`, `Mat4`), pz-data-models (through pz-skeleton) | vectors, quaternions and matrices for the pose maths of animated models (roadmap 8.2b, task M2; owner decision 2026-11-08: no linear-algebra code of our own); 32-bit float types only, pure Rust, no C toolchain, no dependencies of its own. The game's rules (clip sampling, mixing, root motion) are our code over its types |
| ufbx | 0.11.5 (pinned with `=`) | MIT OR Unlicense (the vendored C library ufbx: MIT OR public domain) | pz-data-models (`fbx`) | reads the 2,031 FBX files of the install, binary 7.2 to 7.5 and ASCII (spec models-formats MF5; owner decision 2026-11-08: a third-party crate for the standard formats). The Rust binding compiles the single-file C library with the `cc` crate, so **a C compiler is needed at build time** (gcc 16 on the development machine: no issue); no network step, no system library |
| gltf | 1.4.1 (pinned with `=`, `default-features = false`, features `utils` and `names`) | MIT OR Apache-2.0 | pz-data-models (`glb`) | reads the 59 binary glTF files of the install (MF6). The `import` feature (image decoding) is off. Brings gltf-json, gltf-derive (proc macro), byteorder and lazy_static; serde and serde_json are already in the build |
| libloading | 0.8.9 | ISC | pz-audio (also pulled in by wgpu) | opens the user's installed FMOD libraries at run time and looks their functions up by name (dlopen on Linux and macOS, LoadLibrary on Windows); nothing of FMOD is linked at build time or shipped (docs/design/audio.md, section 5; docs/legal-notes.md, "FMOD (2026-11-04)"). Added 2026-11-05 with roadmap step 8.1, task A3; it was already in the build through wgpu, so the lock file is unchanged |
| rusqlite | 0.32.1 (feature `bundled`; brings libsqlite3-sys 0.30.1 with the SQLite C library, public domain, built from the vendored source) | MIT | pz-save (`database`) | reads and writes `players.db` and `vehicles.db` of a world folder, SQLite files with the stock's own tables (spec save/vehicles-players.md D1, D4); the bundled library needs no system SQLite. Pulls fallible-iterator, fallible-streaming-iterator, hashlink (hashbrown 0.14, ahash, once_cell, zerocopy) and smallvec, all MIT OR Apache-2.0 |
| crc32fast | 1.5.4 | MIT OR Apache-2.0 | png, flate2, pz-protocol | chunk checksums; pz-protocol checks the CRC-32 in the inflated chunk header (spec P3.6) |
| flate2 | 1.1.10 | MIT OR Apache-2.0 | png, pz-protocol | inflate; pz-protocol inflates the zlib stream of a map chunk download (spec packets-first-set P3.2) |
| bcrypt | 0.19.0 | MIT | pz-net | the password field of the login packet: bcrypt cost 12 with the fixed public salt, of the hex MD5 of the password (spec login-handshake L3); pulls blowfish, base64, subtle, getrandom (unused: the salt is fixed) |
| md-5 | 0.10.6 | MIT OR Apache-2.0 | pz-net | MD5 of the password before bcrypt (spec login-handshake L3) |
| socket2 | 0.5.10 | MIT OR Apache-2.0 | pz-net (`socket`) | sets the UDP receive buffer to 8 MB, which `std::net::UdpSocket` cannot; chunk bursts of megabytes arrive in milliseconds |
| wgpu | 30.0.1 | MIT OR Apache-2.0 | pz-render-vanilla, pz-client | GPU API for the vanilla view and the offscreen render (pz-client also makes the window's swapchain with it) (docs/design/architecture.md: wgpu with WGSL); Vulkan backend and WGSL front end only |
| wesl | 0.6.0 (pinned with `=`) | MIT OR Apache-2.0 | pz-render-vanilla (build dependency) | assembles each shader module from its WESL parts (WGSL with `import`, one job to a file) into the WGSL string wgpu takes, at build time (`build.rs`); pure Rust, no extra toolchain, output validated by wgpu's naga at pipeline creation. Pre-1.0: pinned exactly. Added 2026-11-08 with the shader split |
| sdl3 | 0.22.0 | MIT | pz-platform | the window, the event queue and the gamepads (docs/dev/conventions.md: decided 2026-11-03; added 2026-11-04 with roadmap step 8.1). Features: `raw-window-handle` only; no audio, image, ttf or mixer feature. Dynamic link to the system SDL3 library through pkg-config (default features), so the build needs no network and no C compiler |
| sdl3-sys | 0.7.3+SDL-3.4.20 | Zlib | sdl3 | the raw bindings. SDL itself (the native library, `libSDL3.so`, 3.4.16 on the development machine) is Zlib licensed and is **not** built or shipped by the workspace yet: a release must ship it (or build it with the `build-from-source` feature) with its licence text |
| serde | 1.0.229 | MIT OR Apache-2.0 | pz-settings, pz-probe-kit, pz-lua-api | derives the settings file layout and the serialisable server-wide switch values |
| toml | 1.2.0 | MIT OR Apache-2.0 | pz-settings, pz-modules | reads the settings file `pzr-settings.toml` and reports the line and column of a mistake (docs/design/engine-settings.md); `pz-modules` reads `module.toml` and `settings/modules.toml` the same way; reader and serde support only, no writer |
| semver | 1.0.28 | MIT OR Apache-2.0 | pz-modules | Cargo's version and requirement syntax for a module's `version` and its `[dependencies]` (spec mods/pzr-layout.md PM2.2), a public rule that is not worth retyping |
| luajit-src (LuaJIT 2.1, git c6ffc14) | 210.7.4+c6ffc14 (pinned with `=`) | MIT (LuaJIT is Copyright 2005-2026 Mike Pall, MIT) | pz-lua | the Lua VM: the build script copies this source, applies the project's 46-patch series (`crates/libs/lua/luajit-patches/`, `0001` to `0046`, one behaviour each: table order, number text and `string.format`, Java `%`, lexer and string-library rules, error texts, call-depth limit, negative-zero and NaN keys, Unicode string units, coroutine and protected-call rules, the fdlibm math routines, the ported digits of `%e %f %g`; steps 2.8 and 6.1a to 6.1i, listed in that folder's README) and links the result statically. The licence text (`luajit2/COPYRIGHT` in the crate) must ship with binaries. The crate's Rust code is not used, only its source tree |

## fdlibm (source copied into the VM patch series)

Patch `0045-fdlibm-math-functions.patch` (`crates/libs/lua/luajit-patches/`) adds the file `lj_fdlibm.c` to the VM. It is the C source of **fdlibm 5.3**, the
freely distributable math library of Sun Microsystems that the JRE's `StrictMath` is, taken from netlib (`https://www.netlib.org/fdlibm/`, 2026-11-05):
`s_scalbn.c k_rem_pio2.c e_rem_pio2.c k_sin.c k_cos.c k_tan.c s_sin.c s_cos.c s_tan.c s_atan.c e_atan2.c e_asin.c e_acos.c e_exp.c e_log.c e_log10.c s_expm1.c
e_sinh.c e_cosh.c s_tanh.c e_pow.c` (and the trivial `copysign`), used for `math.sin cos tan asin acos atan atan2 sinh cosh tanh exp log log10 pow` and the
operator `^`. Our changes are listed at the top of `lj_fdlibm.c`: one translation unit, ANSI function headers, the two 32-bit halves of a double read and
written through small functions, constants prefixed per source file; the algorithms and constants are unchanged. Each source section keeps its notice. It
ships inside the VM with the engine, so the notice text below must ship with binaries. Licence: the Sun permission notice (permissive; "use, copy, modify, and
distribute ... freely granted, provided that this notice is preserved"). The exact texts, as they stand in the files:

```
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunSoft, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
```

(`s_scalbn.c k_rem_pio2.c e_rem_pio2.c k_sin.c k_cos.c s_sin.c s_cos.c s_tan.c s_atan.c e_atan2.c e_asin.c e_acos.c e_log.c e_log10.c e_sinh.c e_cosh.c s_tanh.c`)

```
Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.

Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
```

(`e_exp.c e_pow.c s_expm1.c`)

```
Copyright 2004 Sun Microsystems, Inc.  All Rights Reserved.

Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
```

(`k_tan.c`)

## Development-only dependencies (used directly by `pz-*` crates)

Used only by tests, benchmarks, probes or examples (`dev-dependencies`). They are not linked into the shipped program and need no licence text in a release, but stay listed for the audit. Today: the XML reader comparison and the square-list layout benchmark.

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| quick-xml | 0.42.0 | MIT | pz-data (`xml_bench` example, dev-dependency only) | XML reader candidate benchmarked against the in-house reader; not used by the engine |
| roxmltree | 0.21.2 | MIT OR Apache-2.0 | pz-data (`xml_bench` example, dev-dependency only) | same |
| xmlparser | 0.13.6 | MIT OR Apache-2.0 | pz-data (`xml_bench` example, dev-dependency only) | same |
| smallvec | 1.16.4 (pinned with `=`) | MIT OR Apache-2.0 | pz-entities (`entities_bench` example, dev-dependency only) | one of the square-list layouts the edit-rate benchmark compares; not used by the engine (already in the lockfile through wgpu's dependencies) |
| rayon | 1.12.0 (pinned with `=`) | MIT OR Apache-2.0 | pz-entities (old tree: `shard_bench` example, dev-dependency only); pz-entities (new tree, `crates/core`: normal dependency, added 2026-11-07 for K3) | the worker pool. Old tree: the region-sharding benchmark runs both designs on it (the pool the entity-store spike measured with). New tree: the parallel executor of the scheduler core runs the chains of a wave on it; it runs closures that borrow the stage in safe code, so the core keeps `#![forbid(unsafe_code)]` (docs/design/ecs.md section 25). rayon, rayon-core, crossbeam-deque, crossbeam-epoch, crossbeam-utils and either below are therefore linked into the new tree's engine |
| bevy_ecs | 0.20.1 (pinned with `=`), default features off, features `std`, `async_executor`, `multi_threaded` | MIT OR Apache-2.0 | pz-entities (`crates/core`, the `vs_bevy` benchmark, dev-dependency only; added 2026-11-12) | the scheduler of bevy, benchmarked against the scheduler of the core on the same generated schedules (`docs/performance/ecs-benchmarks.md`). Only the `bevy_ecs` crate (no engine crates), never a normal dependency, never in a shipped crate |
| bevy_tasks | 0.20.1 (pinned with `=`), feature `multi_threaded` | MIT OR Apache-2.0 | pz-entities (`crates/core`, the `vs_bevy` benchmark, dev-dependency only; added 2026-11-12) | the worker pool of bevy's multi-threaded executor; `bevy_ecs` does not re-export it, and the benchmark sets its size (1, 2 and 8 workers) |

## Build-time dependencies (build scripts only)

Run while building `pz-lua`; not linked into the program.

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| cc | 1.11.0 | MIT OR Apache-2.0 | pz-lua (build script) | picks the C compiler and its flags for the LuaJIT makefile |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | cc | finds the MSVC tools on Windows |
| shlex | 2.0.1 | MIT OR Apache-2.0 | cc | splits compiler flag strings |
| which | 8.0.6 | MIT | luajit-src | dependency of the crate's own build code, which pz-lua does not call |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | sdl3-sys (build script) | finds the system SDL3 library (the one `libSDL3.so` of the machine) |
| vcpkg | 0.2.15 | MIT OR Apache-2.0 | sdl3-sys (build script) | looks for SDL3 in a vcpkg tree; unused on Linux |
| clap | 4.6.7 (pinned with `=`; `derive`, `std`, `help`, `usage`, `error-context`) | MIT OR Apache-2.0 | pz-client (new tree), pz-server (new tree) | the command lines of the client and the server (derive API); the plugins know no command line, the apps derive their flags and hand the plugins plain options |
| signal-hook | 0.3.18 | MIT OR Apache-2.0 | pz-time (new tree; the run loop's signals) | catches SIGINT, SIGTERM and SIGUSR1 into flags without `unsafe` on our side, so a server stops and saves on a signal |

## Dependencies of the program's dependencies (transitive)

Pulled in by the crates above, grouped by the dependency that brings them (the `png` stack, `sha2`, `hecs`, `serde_json`, `toml` and `serde`, `wgpu`). Sorted by that parent, then by name.

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crc32fast, sha2 | build configuration |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | digest | hashing buffers |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | digest | hashing traits |
| generic-array | 0.14.7 | MIT | digest | fixed-size arrays |
| simd-adler32 | 0.3.10 | MIT | fdeflate, miniz_oxide | checksums |
| typenum | 1.20.1 | MIT OR Apache-2.0 | generic-array | type-level numbers |
| spin | 0.12.3 | MIT | hecs | mutex and lazily built tables inside hecs |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | miniz_oxide | checksums |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | png, sdl3 | flag types |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | png | inflate |
| miniz_oxide | 0.8.9, 0.9.1 | MIT OR Zlib OR Apache-2.0 | png, flate2 | inflate |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | serde | derive macros (build time) |
| itoa | 1.0.18 | MIT OR Apache-2.0 | serde_json | integer formatting |
| memchr | 2.8.3 | Unlicense OR MIT | serde_json, pz-data-models | byte search (the DirectX text reader skips blocks with it) |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | serde_json, serde, toml | serialization traits |
| zmij | 1.0.23 | MIT | serde_json | float formatting |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | sha2 | CPU feature detection |
| clap_builder | 4.6.7 | MIT OR Apache-2.0 | clap | the parser behind the derive |
| clap_derive | 4.6.7 | MIT OR Apache-2.0 | clap | derive macros (build time) |
| clap_lex | 1.1.1 | MIT OR Apache-2.0 | clap_builder | splits raw arguments |
| anstyle | 1.0.14 | MIT OR Apache-2.0 | clap_builder | text styles of the help output |
| heck | 0.5.0 | MIT OR Apache-2.0 | clap_derive | case conversion of flag names (build time) |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 | signal-hook | the table of handlers |
| errno | 0.3.14 | MIT OR Apache-2.0 | signal-hook-registry | the thread's error number |
| digest | 0.10.7 | MIT OR Apache-2.0 | sha2 | hashing traits |
| serde_spanned | 1.1.2 | MIT OR Apache-2.0 | toml | source spans in TOML errors |
| toml_datetime | 1.1.2 | MIT OR Apache-2.0 | toml | TOML date types |
| toml_parser | 1.1.5 | MIT OR Apache-2.0 | toml | TOML parser |
| winnow | 1.0.4 | MIT | toml_parser | parser combinators |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| arrayvec | 0.7.8 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| bit-set | 0.10.0 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| bit-vec | 0.9.1 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| codespan-reporting | 0.13.1 | Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| document-features | 0.2.12 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| foldhash | 0.2.0 | Zlib | wgpu (and its dependencies), hecs | supporting crate of wgpu and hecs |
| gpu-allocator | 0.28.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| half | 2.7.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | wgpu (and its dependencies), hecs | supporting crate of wgpu and hecs |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| tikv-jemallocator, tikv-jemalloc-sys | 0.7.0, 0.7.1 (pinned with `=`) | MIT OR Apache-2.0 (the bundled jemalloc 5.3.1 is BSD-2-Clause) | pz-allocator (feature `jemalloc`, off by default; `tikv-jemalloc-sys` is also a direct dependency of the feature `jemalloc-purge`, for the one `mallctl` call that purges free pages) | an allocator to compare with the C library's (MEM9, MEM9b, [allocators](docs/performance/allocators.md)); the crate builds jemalloc from bundled source (a C compiler and `make` are needed at build time, only when the feature is on) |
| mimalloc, libmimalloc-sys | 0.1.52, 0.1.49 (pinned with `=`) | MIT | pz-allocator (feature `mimalloc`, off by default) | an allocator to compare (MEM9); builds mimalloc from bundled source (C compiler at build time, only when the feature is on) |
| rpmalloc, rpmalloc-sys | 0.2.2, 0.2.3 (pinned with `=`) | MIT OR Apache-2.0 (the bundled rpmalloc C library: public domain or MIT) | pz-allocator (feature `rpmalloc`, off by default; features `thread_cache` and `global_cache`) | an allocator to compare, named by the owner (MEM9); builds rpmalloc from bundled source (C compiler at build time, only when the feature is on) |
| libc | 0.2.191 | MIT OR Apache-2.0 | wgpu (and its dependencies), sdl3, pz-audio (Unix only) | supporting crate of wgpu; C types for sdl3; `mmap` and `munmap` of the sound bank files so FMOD points its sample data into the file's pages (MEM3, D380); already in the build, the lock file gains only the dependency line |
| libloading | 0.8.9 | ISC | wgpu (and its dependencies); also used directly by pz-audio, see the program table above | supporting crate of wgpu |
| libm | 0.2.16 | MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| litrs | 1.0.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| log | 0.4.35 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| naga | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| naga-types | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| ordered-float | 5.5.1 | MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| presser | 0.3.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| profiling | 1.0.18 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| quote | 1.0.47 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | wgpu (and its dependencies), pz-platform, sdl3 | the traits a window implements so wgpu can make a surface on it; pz-platform implements them for its window type |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| smallvec | 1.16.4 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| spirv | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| syn | 2.0.119 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| syn | 3.0.9 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| wgpu-core | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-core-deps-windows-linux-android | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-hal | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-naga-bridge | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-types | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| zerocopy | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| zerocopy-derive | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | rayon | worker pool inside rayon |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | rayon-core | work-stealing queues |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | crossbeam-deque | memory reclamation for the queues |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | rayon-core, crossbeam-deque, crossbeam-epoch | supporting crate of crossbeam |
| either | 1.19.0 | MIT OR Apache-2.0 | rayon | two-way enum |

## Pulled in by wesl at build time (added 2026-11-08)

From `cargo tree -p wesl@0.6.0` on x86_64-unknown-linux-gnu; they are used by the build script only and are not in the program.

| Crate | Version | Licence | Brought in by | What it is |
|---|---|---|---|---|
| aho-corasick | 1.1.5 | Unlicense OR MIT | wesl (build time) | supporting crate of wesl |
| annotate-snippets | 0.12.17 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| anstream | 1.0.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| anstyle-parse | 1.0.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| anstyle-query | 1.1.5 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | wesl (build time) | supporting crate of wesl |
| colorchoice | 1.0.5 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| convert_case | 0.10.0 | MIT | wesl (build time) | supporting crate of wesl |
| derive_more | 2.1.1 | MIT | wesl (build time) | supporting crate of wesl |
| derive_more-impl | 2.1.1 | MIT | wesl (build time) | supporting crate of wesl |
| fnv | 1.0.7 | Apache-2.0 / MIT | wesl (build time) | supporting crate of wesl |
| glob | 0.3.4 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| itertools | 0.15.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| lalrpop-util | 0.23.2 | Apache-2.0 OR MIT | wesl (build time) | supporting crate of wesl |
| lexical | 7.0.5 | MIT/Apache-2.0 | wesl (build time) | supporting crate of wesl |
| lexical-core | 1.0.6 | MIT/Apache-2.0 | wesl (build time) | supporting crate of wesl |
| lexical-parse-float | 1.0.6 | MIT/Apache-2.0 | wesl (build time) | supporting crate of wesl |
| lexical-parse-integer | 1.0.6 | MIT/Apache-2.0 | wesl (build time) | supporting crate of wesl |
| lexical-util | 1.0.7 | MIT/Apache-2.0 | wesl (build time) | supporting crate of wesl |
| lexical-write-float | 1.0.6 | MIT/Apache-2.0 | wesl (build time) | supporting crate of wesl |
| lexical-write-integer | 1.0.6 | MIT/Apache-2.0 | wesl (build time) | supporting crate of wesl |
| logos | 0.16.1 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| logos-codegen | 0.16.1 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| logos-derive | 0.16.1 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| regex-automata | 0.4.18 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| regex-syntax | 0.8.11 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| semver | 1.0.28 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| unicode-xid | 0.2.6 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | wesl (build time) | supporting crate of wesl |
| wesl-core | 0.1.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| wesl-macros | 0.6.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| wgsl-parse | 0.6.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |
| wgsl-types | 0.6.0 | MIT OR Apache-2.0 | wesl (build time) | supporting crate of wesl |

## Pulled in by bevy_ecs (development only, added 2026-11-12)

From `cargo tree -p pz-entities -e normal,dev` on x86_64-unknown-linux-gnu, minus the normal tree. They are built only for the benchmarks and tests of `pz-entities` and are not in the program. Licences as the crates declare them; all are permissive.

| Crate | Version | Licence | Brought in by |
|---|---|---|---|
| bevy_ecs_macros, bevy_ecs_macro_logic, bevy_macro_utils, bevy_platform, bevy_ptr, bevy_utils | 0.20.1 | MIT OR Apache-2.0 | bevy_ecs, bevy_tasks |
| arrayvec 0.7.8, bitflags 2.13.2, bumpalo 3.20.3, cfg-if 1.0.5, disqualified 1.1.0, fixedbitset 0.5.9, hashbrown 0.16.1, log 0.4.35, nonmax 0.5.5, proc-macro2 1.0.107, quote 1.0.47, smallvec 1.16.5, syn 2.0.119 and 3.0.9, thiserror 2.0.21 and its macros, thread_local 1.1.10, toml_datetime 1.1.3, toml_edit 0.25.19, toml_parser 1.1.5, unicode-segmentation 1.13.3, unicode-xid 0.2.6, unsynn 0.3.0, variadics_please 2.0.0, crossbeam-queue 0.3.14, futures-core 0.3.34, futures-io 0.3.34, rustc-hash 2.1.3 | as listed | MIT OR Apache-2.0 | bevy_ecs |
| async-channel 2.5.0, async-executor 1.14.1, async-task 4.7.1, atomic-waker 1.1.2, concurrent-queue 2.5.0, equivalent 1.0.3, event-listener 5.4.2, event-listener-strategy 0.5.4, fastrand 2.5.0, futures-lite 2.6.1, indexmap 2.14.2, parking 2.2.1, pin-project-lite 0.2.17 | as listed | Apache-2.0 OR MIT | bevy_tasks (the async executor), bevy_ecs |
| convert_case 0.10.0, derive_more 2.1.1 and its macros, mutants 0.0.3, slab 0.4.12, winnow 1.0.5 | as listed | MIT | bevy_ecs, bevy_macro_utils |
| slotmap 1.1.1 | 1.1.1 | Zlib | bevy_ecs |
| unicode-ident 1.0.27 | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | proc-macro2 |
