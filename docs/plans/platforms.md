# Platforms beyond desktop (far future, not scheduled)

Owner idea, 2026-11-04: Xbox (UWP or GDK) and mobile support as a late goal. It gives the port a reason to exist beyond "it is
rewritten in Rust": the original's Java runtime keeps it on desktop. Other Rust game ports have reached the Xbox. Nothing here
is a commitment, and nothing is built. The only thing that matters now is not to make later porting harder.

## Why it may be possible

- SDL3 is the planned platform layer (`pz-platform`), not `winit`. SDL3 has first-class mobile support (Android, iOS) and
  console ports exist for it; **to verify before relying on it:** which Xbox target SDL3 supports (GDK for Xbox One and Series is
  the likely one; UWP or WinRT support was dropped in SDL3 as far as the assistant knows, which would make GDK the route) and how
  retail versus dev-mode consoles differ.
- `wgpu` runs on Direct3D 12 (Xbox, Windows), Vulkan (Android, Linux) and Metal (iOS). The current build enables only Vulkan;
  the other backends are cargo features to turn on per platform.
- The simulation crates are plain Rust with no I/O, which ports anywhere.

## What stands in the way (to design for early, build late)

| Issue | Note |
|---|---|
| JIT | The patched LuaJIT's JIT needs executable memory. Retail Xbox and iOS forbid it; Android and dev-mode consoles usually allow it. The interpreter-only build (the 5.1.5 fallback, or LuaJIT with the JIT off, still 1.1x to 1.5x faster than stock 5.1) is the fallback on those targets. Keep the JIT a run-time and build option |
| Game files | The port reads the user's own install (assets, scripts, Lua). Consoles and phones do not have a Project Zomboid install; the user would have to copy the files onto the device. A legal question for TIS as well, to ask when the project is shown |
| Steam | Steam integration is desktop only (and loaded from the user's install); consoles and phones use other identity and networking services, or none |
| Input and UI | The shipped Lua UI expects a mouse and keyboard (and has gamepad support); touch needs a mapping layer; the UI scale and layout for small screens are the original's |
| Performance and memory | The 3 GB-heap style budgets of the original do not apply; map data is read on demand, which helps. Needs measuring on real hardware |
| Filesystem | Sandboxed storage on consoles and phones: all paths already come from `.local/config.toml`-style settings, never hard-coded; keep it that way |
| Audio | The game's sound is FMOD Studio banks (4,620 events); the install's FMOD libraries are x86-64 Linux here, so a device has no usable runtime unless the user supplies FMOD for that platform (their own acceptance of FMOD's terms; bank compatibility unconfirmed) or FMOD's agreement allows more. Without it the fallback mixer plays about 0.5 percent of the sound names. [audio](../design/audio.md), sections 1 and 8 |
| Dynamic loading | Native libraries (Steam) are loaded at run time on desktop; not possible on some targets. Keep optional features behind cargo features |
| Threads | Some targets restrict thread count; the parallel phases use about 8 workers by design, make the count a setting |

## Rules for the code now

1. All platform code stays in `pz-platform` (and the Steam loading in `pz-net`); no desktop-only APIs in simulation or render
   crates.
2. `wgpu` backend features are chosen per target in the client crate's manifest, not in render crates.
3. File paths come from settings, never constants; no reliance on the current working directory.
4. Nothing assumes a mouse: input goes through an action layer in `pz-platform` (keys, pointer, gamepad, touch).
5. The Lua VM build keeps a JIT-off configuration working and tested.
6. No unbounded threads; worker count is a setting.

## Order if it ever starts

Desktop parity first. Then Android (closest to Linux: SDL3, Vulkan, JIT allowed), then Windows on ARM and handheld PCs, then Xbox
dev mode, then iOS and retail Xbox where the JIT-off build is needed. Each target gets its own milestone with the
[parity policy](../design/parity-policy.md) unchanged: the faithful profile must match on every platform.

## Owner decisions (2026-11-04)

- **JIT off on restricted targets.** Console and phone builds run the interpreter-only configuration. It is still faster than the
  original's Lua runtime (measured 1.1x to 1.5x on the UI toolkit against patched stock 5.1), so this is not a regression against
  the original.
- **Game files are the user's job.** The user bundles their own game files; the project distributes at most the executable (or the
  user builds it). Nothing from the game is ever shipped by the project. This is the same rule as on desktop, applied to devices.
- **No Steam on these targets.** Identity and server lists come from elsewhere or from nothing.
- **Multiplayer by direct server address.** The vanilla protocol is RakNet over UDP (default port 16261) and needs no Steam in no-Steam
  mode, so a console or phone client can join servers by typing an address, in the same way as the desktop no-Steam path. Servers
  (ours or the original's) stay desktop or Linux hosts; hosting on a console is not a goal for the baseline (see the peer-to-peer idea below). Prototype first with a build that only
  joins a server, to learn what the platform allows (UDP socket permissions, loopback and LAN rules, the capability each store
  package needs; dev mode is the first place to try). Whether retail consoles let apps connect to arbitrary addresses is **to
  verify** per platform; do not assume.
- **Prototype before promising.** An Xbox dev-mode prototype can come well before parity is finished if it only draws the world and
  joins a server, to test the platform layer early; it counts for nothing against the milestones.

## Peer-to-peer hosting through a middleman (owner idea, 2026-11-04; far future)

A console or phone could host a game if players connect peer to peer, with a small middleman server that makes the host visible.
Web games do this. How it could fit:

- **Directory and signalling:** a lobby service where a host registers a session name and its reachable addresses, and clients ask
  for the list and for the host's address; the service exchanges the addresses and times a simultaneous UDP send so that both sides'
  NATs open (hole punching).
- **Relay fallback:** when punching fails (strict or carrier NATs, many mobile networks), the service forwards the UDP packets
  between client and host. To a vanilla client the relay looks like an ordinary server at an ordinary address, so **unmodified
  vanilla clients can join** a hosted console game through it; only the host needs our software.
- **Where it lives:** an extension crate (`pz-ext-relay`, see [extensions](extensions.md)), off by default, never in the parity baseline;
  the middleman is a separate small service, run by whoever wants it (the project is private; it does not run one).
- **Open questions:** relay bandwidth and cost; abuse and privacy (the relay sees all traffic, so the same trust rules as any proxy);
  console platform rules for peer connections and for acting as a server (to verify per platform); host performance on a console;
  how the server list reaches the game UI (the shipped Lua has a server browser built for Steam; a no-Steam path needs a source for
  the list).
