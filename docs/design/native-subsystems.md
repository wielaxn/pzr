# Native subsystems

In the pinned build the original delegates several subsystems to closed native libraries in the install's
`natives/` folder. The jar contains only the JNI declarations for them, not the logic.

**Rule: never disassemble, decompile or otherwise reverse engineer these libraries.** The licence forbids it and
this project's process does not need it. Their behaviour is specified by oracle runs. The Java-side JNI
declarations (class E) are readable by spec writers for call signatures.

| Library (size) | What it does for the game | Our approach |
|---|---|---|
| `libPZPopMan64.so` (9 MB) | Zombie population: where zombies exist, spawn and despawn, movement of off-screen zombies | Reimplement in `pz-zombies` from oracle specs. First candidate for the performance prototype |
| `libPZPathFind64.so` (0.6 MB) | Pathfinding for characters | Reimplement in `pz-nav`; compare path distributions with the oracle, not exact paths |
| `libLighting64.so` (0.2 MB) | Light propagation and per-square light values | Reimplement in `pz-light`; exact comparison on fixed scenes |
| `libPZClipper64.so` | Polygon clipping (vehicle and building geometry) | Reimplement in `pz-nav` or use a well-tested Rust clipping crate; verify against the oracle |
| `libPZBullet64.so`, `libPZBulletNoOpenGL64.so` | Physics, mainly vehicles | Reimplement in `pz-vehicles` or evaluate a Rust physics crate; verify against the oracle |
| `libRakNet64.so`, `libZNetJNI64.so`, `libZNetNoSteam64.so` | Networking, server browser, port mapping | Reimplement a compatible transport and the protocol in `pz-net` and `pz-protocol`, specified from packet captures between a real client and a real server ([networking](#networking-compatibility)). Steam pieces load the user's installed library |
| `libfmod*.so`, `libfmodstudio.so`, `libfmodintegration64.so` | Audio | Load the user's installed copy at runtime (to verify) |
| `libBink2x64.so`, `libbink64.so` | Video playback | Skipped |
| `libjassimp64.so` | Model import | Use Rust model-loading crates for the shipped formats; verify |
| `libimgui-java64.so` | Debug UI | Not needed |
| `libsteam_api.so` | Steam | Load the user's installed copy at runtime (to verify) |

## How to specify one

1. Read the JNI declarations in the Java (spec writers only) to learn the calls the game makes.
2. Write oracle scenarios that drive those calls through the real game and record inputs and outputs.
3. Write the behavioural spec from those recordings. See the [spec guide](../parity/spec-guide.md).
4. Implement from the spec. Verify with a harness ([workflow](../parity/workflow.md)).

## Notes

- Population, pathfinding and lighting are also the subsystems with the largest performance cost in the
  original, so they are the first place Rust should win. Parity must be measured before speed.
- A faster algorithm that changes which path a zombie takes changes gameplay. It is acceptable only if the
  distribution of outcomes matches the oracle.

## Networking compatibility

Goal: a vanilla client joins a server built from this project, and this project's client joins a vanilla
server, with the same multiplayer behaviour as the original. This is the same approach as Horizon, whose
`horizon-protocol` speaks Minecraft's protocol so vanilla players can join.

- **Wire format** (packet types, field layouts, ordering, handshake, version checks) is specified from packet
  captures between a real client and a real server on our own machines (class B), plus readings of the packet
  classes by spec writers (class E). Specs describe fields and sequences, not the original's classes.
- **Transport:** the original's UDP layer is the closed RakNet library. Open-source RakNet is under a
  permissive licence, which makes it a possible reference (class F; check the licence and whether the original
  is stock RakNet by capture before relying on it). Reliability, ordering and channel behaviour are specified
  from captures.
- **Replication semantics** are the hardest part: which side is authoritative for what (players, zombies,
  vehicles, containers), when state is sent, and how the vanilla client reacts. Measure how much authority the
  original gives clients before designing replication. The Rust server must send what a vanilla client expects.
- **Steam:** start with the no-Steam mode the original already supports (`-Dzomboid.steam=0`). Steam
  authentication and the server browser come after, by loading the user's installed Steam library.
- **Mods:** the server announces its mod list as vanilla clients expect; clients load the mods from their own
  copies. Server Lua runs on our Lua runtime, so the Lua-visible behaviour a vanilla client relies on is the
  same.
- **Harness:** protocol harnesses replay recorded sessions against our server and compare the responses
  (exact for handshakes and fixed responses, statistical where state depends on randomness), and run our
  client against the stock dedicated server. See [oracle](../parity/oracle.md).
