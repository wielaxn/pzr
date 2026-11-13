# Wasm mods and the vanilla-as-a-mod idea

Status: design notes from the owner's decisions of 2026-11-12. Nothing is built or scheduled. Late work: after the vanilla game is playable and the mod loader (milestone A4) works. The vanilla-as-a-mod idea below is part of the same design; [extensions](../plans/extensions.md) points here.

## What a wasm mod is

- A mod for features that cannot be made in Lua. Mods of this kind are Lua and WebAssembly (wasm) only. There are no native Rust mods and no dynamic libraries.
- A wasm mod is a plugin on the engine's own plugin API ([ecs](ecs.md) sections 12 and 13): it registers components, resources, events and systems with declared access into the named stages and sets, and the scheduler orders and runs them like first-party ones. That is the reason the scheduler is built as it is.
- There is no separate mod API and no SDK. The mod is built from the engine's own source: it depends on the engine's plugin-facing crates as ordinary Cargo dependencies and is compiled for `wasm32`. Under `cfg(target_arch = "wasm32")` those crates reach the host's world through a thin set of host calls; natively they run in process. The engine crates are the API.
- Lua meets the wasm systems only at the hooks between stages (ecs.md 13.3).

## Consequences

- The plugin-facing crates must compile for wasm32: no threads, files or sockets outside capability-gated modules. Watch for it in new code.
- A modder needs the engine source to build. A player needs only the built `.wasm`. A prebuilt engine without source cannot be built against; that is accepted.
- The API does not need to be stable. A refactor may break mods; a mod is rebuilt against the engine version it declares.
- Per-entity calls across the wasm boundary are the cost (ecs.md 13.2), so the host offers bulk queries and keeps hot paths on the host side.

## Runtime

wasmtime, the most mature (Bytecode Alliance; Cranelift, fuel and epoch limits, the component model); a third-party crate to justify when it is picked up. Lead's note: wasmtime needs a JIT, which some targets forbid (`docs/plans/platforms.md`); keep the host-call layer behind our own trait so an interpreter such as wasmi can stand in.

## Versions

The engine's version has a structure number and a patch number. A mod declares the pair it was built against.

- The structure number changes when the ECS structure changes: systems, stages or sets added, removed or renamed; components or resources added, removed or renamed; any change to what a component or resource stores (its fields and their types). Logic alone, with the same systems, components and resources, does not change it.
- The patch number changes for everything else that ships.
- Load rule: a different structure number: refused. The same structure number: loads; the same patch: no warning; a different patch, older or newer than the engine's: a warning, not a refusal.
- Lead's note: a refactor easily forgets the bump. A gate should derive a fingerprint of the registered systems, components and resources (names, access sets, field types) and fail a change that alters it without a bump. The fingerprint also goes into the mod's declaration, so a wrong claim is caught. The warning should say which side is newer.

## Compatibility with vanilla

Wasm mods are not meant to be vanilla compatible. A mod that has to go beyond Lua has already left vanilla, so there is no reason to support vanilla for it. The mod info says so: it may try to work, with no promise. The same holds for Lua mods: they may break saves, and the engine does not try to prevent it. A replaced first-party plugin's save data and messages are not kept compatible with vanilla either. The compatibility rule ([parity-policy](parity-policy.md)) is about the engine's fixes and the shipped game's content and stays as it is: no fix may make vanilla mods, data or saves work here but not in vanilla.

## Sandboxing

A wasm system runs inside a wave under its declared access, so the access rules, not trust, keep it safe. Capabilities per plugin, declared in its manifest (read this data, write that component, open this file, draw, play sound, use the network) and granted by the host. A mod on a mod gets a subset of what the plugin under it holds. Only the engine's own privileged plugins hold the host capabilities (window, GPU, files, sockets). Open: the trust rules for a server plugin in multiplayer; the host-call shape for bulk queries.

## Replacing first-party plugins (idea)

The first-party crates are already plugins on the same API. Keep them native (speed on weak 2-core machines), give each a stable id, and let a wasm plugin replace any of them by offering the same components and systems. Running the whole engine as wasm is not planned: boundary calls, copies, harder threads, no direct GPU, audio or file access. Tests may compile a first-party plugin to wasm to prove the API is enough.

## Vanilla as a mod, with a fallback menu (idea, owner 2026-11-12)

The game we run today becomes one mod among others, the vanilla mod. The vanilla mod is the shipped Lua (menus, windows, crafting, farming and the rest) and the shipped data it reads; it is not the Rust engine and not the emulated-Java layer (owner, 2026-11-12). Those two are the engine: they are always there, with the vanilla mod on or off. Turning vanilla off removes the shipped Lua, nothing else; the engine's Rust systems (movement, collision, animation, items, zombies and the rest) stay available as plugins to whatever mod builds on the engine, and the emulated-Java classes stay as the layer both the shipped Lua and our own framework draw and read through. The engine ships a small fallback main menu of its own whose only page is the mod menu. In the mod menu the player can turn the vanilla mod off entirely. With it off, the process is only the Rust engine and the fallback menu: nothing of the shipped Lua loads, and a mod that builds on the engine alone provides everything else (its own menus, rules, content). People who want an extremely custom game build it this way and handle everything themselves. That is where Lua-only and wasm mods meet: a game mod in either language, on the engine's API, with no shipped Lua under it.

What it needs, as the lead sees it (to check when it is picked up):
- The mod loader treats the vanilla mod as an ordinary entry that names the install it reads (the shipped Lua and assets). A mod that does not list it never touches the install's Lua.
- The fallback menu is Lua (owner, 2026-11-12), written in our own UI framework, which ships with the engine (planned place: `media/pzr` or similar, an engine-owned folder, never the install's `media`). It is not the shipped menu, so it works with the vanilla mod off. It lists mods, enable and disable, load order, and starts the chosen game mod. Our framework draws through the same emulated-Java layer the shipped UI does (the UI element, texture and text classes), so it needs nothing of the shipped Lua.
- Debug tools and our own tooling: the tools of ours (the rebuilt ImGui windows, the animation inspector, the time travel viewer: [debug-tools](debug-tools.md)) go on our framework too (lead's recommendation, owner leaning the same way, 2026-11-12). Then they work with the vanilla mod off and on. The stock's own debug windows are shipped Lua; they need the vanilla mod and stay vanilla-only. Open: how much of our framework to build before the tools need it (a small set of window, button, list, text, graph elements is enough to start).
- The fallback menu is also the setup (owner, 2026-11-12). Today a player has to find the game's files through Steam ("browse local files") and point the engine at them; some people cannot do that or take it for a virus. Two cases, by whether the vanilla mod is on:
  - **Vanilla mod off:** the engine runs standalone from its own folder, with our `pzr` files beside it, and needs nothing of the game. No setup, no install.
  - **Vanilla mod on:** the engine must find the official Steam install of the game and read it in place. It does not copy the game's files into its own folder; the standalone folder is only for vanilla off. The setup runs only when the engine does not find that install by itself (not on every first run; someone who put the engine in a proper install sees no setup). When it runs, the fallback menu searches the Steam library folders on the platform, asks for a folder if it finds none, and checks the install against the pinned build (`research-lock.json`). It can be opened again from the mod menu.
  - **Telling an official Steam install from another copy** (owner: not sure how to check): the folder lies in a Steam library's `steamapps/common`, a Steam app manifest for the game sits next to it in `steamapps` and names the installed build, and the game's own files match the pinned build's checksums. Lead's note: this proves "a Steam-installed copy of the pinned build", not ownership; no check is stronger than that without calling Steam, and we should not call Steam.
  - **Starting ours instead of vanilla:** the player has to change the game's launch option in Steam so it starts our engine. Ways to make this painless without being intrusive: (a) the setup page shows the exact text to paste into Steam's launch options for the player's platform, with a copy button, and a short video of the steps (owner's idea); (b) the engine offers to write the launch option itself, only after asking, and only while Steam is closed, because Steam keeps that setting in its user config file, rewrites it on exit and a bad edit can lose the user's settings, so this stays an option behind a clear "do it for me" button, never silent; (c) a drop-in start script of ours placed beside the game's own start file, so the player changes nothing in Steam except, at most, the launch option. How the launch option can start a different program is to be researched on each platform.
  - Lead's notes: (1) the player's own install is the only source; the engine never downloads the game or ships any of it, and the page says so (`docs/legal-notes.md`); (2) a clear page ("we only read your own copy of the game, nothing is sent anywhere") answers the "is this a virus" worry; (3) the engine must not start Steam or the game itself (the rule for agents too); (4) a wrong or unsupported build shows the build it needs. The release bundle (`xtask bundle`, milestone O4) holds the engine, the fallback menu and our framework and nothing of the game.
- A clean engine-level Lua API for such mods. Today the engine API is shaped for the shipped Lua (the emulated Java classes); wasm mods use the plugin API directly, Lua mods need a surface of their own, written once with the wasm one in mind.
- Assets: such a mod brings its own, or points at the install through a data-only dependency. A legal point (`docs/legal-notes.md`): nothing of the install is distributed by us either way.
- The vanilla mod itself, run as a mod, stays vanilla compatible (it is the parity target); a mod made on the engine alone is not, and says so in its mod info.
- Rule for new code now: engine services (world, items, input, drawing) do not assume the shipped Lua is present, and do not assume a plugin is native.

Overlaps: milestone A4 (mods: load order, mod options), the debug tools design (the Lua UI over the emulated-Java layer), the CLI plan (`pzr` commands). Not started; research first: the engine-level API surface and what the boot path assumes about the shipped Lua.
