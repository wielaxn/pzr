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
| `libfmod*.so`, `libfmodstudio.so`, `libfmodintegration64.so` | Audio | Load `libfmod.so` and `libfmodstudio.so` from the user's install at runtime (decided 2026-11-04; 2.03.09; [audio](audio.md), legal reading in [legal notes](../legal-notes.md)); `libfmodintegration64.so` is the game's own Java bridge and is not used |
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

## Threads of the original (measured 2026-11-05)

Why: the baseline is built as threaded as the original (owner, 2026-11-04), so it needs the original's layout: which threads exist, what each does,
how busy each is. Method: the stock dedicated server and the stock client of build 42.22 (Zulu 25.0.1, ZGC), each started by the capture runner
(`tools/protocol/capture.py`, private ports, scratch directories, the client silenced, the GPU route in headless gamescope), with the protocol bots of
`tools/protocol/bot.py` as players. `jstack` of the system JDK attached to the exact process id twice, 60 seconds apart (its dump holds each Java thread's
name, state, stack, and CPU time so far), and `/proc/<pid>/task/*/stat` read at the same two moments for every thread including the native ones the JVM
does not list. Busy = CPU time used in the window divided by the window, in percent of one core (a thread that spins counts as busy). Runs: server with one
bot standing, 62 s; the same with a second bot walking 90 tiles (169 chunks loaded each, 60 s); server with the stock client in game plus a bot, 62 s; the
client in game walking in the default world, 62 s (zombies of the default population around the start, chat and inventory windows open). Source of the
descriptions: the stacks (every statement below was seen in a dump) and class E for what the loop around the stack does (areas only: the network, world, render-thread, main-thread and native path-finding sources). Artifacts: the dumps and stat files are in the
scratchpad of the session (not committed). The numbers are for a quiet world; they show the layout, not the limit of any thread.

### Dedicated server (74 to 75 operating-system threads: 72 listed by the dump including the JVM's own, 3 native)

| Thread (name in a dump; names that are class names of the original are described instead) | What it does | Busy: bot stands / bot walks / client + bot |
|---|---|---|
| `main` | The server loop: three queues of received packets (high priority, player updates, the rest) are drained each cycle; a cycle that passes 70 ms drops the rest of the normal queue and closes the server to new connections; then, at the update rate, one frame step (map pre-update, console commands, world update, sending). Sleeps up to 100 ms between cycles. One thread runs all game simulation on the server. | 0.9 / 1.4 / 3.0 |
| network receive thread | Receives from the network library into the packet queues (polls, sleeps between polls). | 0.4 / 0.3 / 0.4 |
| unnamed native threads (2, plus the process's first thread) | The network library's own threads (receive and timers); not listed by `jstack`. | 0.0 / 0.1 / 0.2 |
| `LoadChunk`, `RecalcAll`, `SaveChunk` | The chunk pipeline: reading chunks from the map files and the save, re-calculating the lighting and flags of a loaded cell, writing chunks back. Each waits on its own queue. | 0.0 / 0.3 + 0.2 / 0.8 + 0.4 |
| chunk download worker (one per player) | One worker per connected player: reads the chunk data a player requested and queues it for sending (limit 4096 pending requests, then "not ready"). | below 0.1 |
| `LOS` | Line-of-sight areas of each player (12 by 12 chunks), woken when a player is added or moves. | 0.0 / 0.9 / 0.5 |
| player and vehicle database writer | Every 500 ms writes the player and vehicle database changes. | below 0.1 |
| collision map feeder | Feeds the collision map to the native pathfinder, one sync per frame. | 0.0 |
| native path-finding worker | Executes the queued path-finding tasks (chunk updates, square updates, vehicle updates, path requests, two requests per update) against the native pathfinder; waits on a notifier when empty. | 0.0 / 0.0 / 0.2 |
| room and region worker | Updates the room and region connectivity (flood-fill regions) in batches, sleeping 20 ms between rounds. | 0.0 |
| memory recycler | Recycles chunk and object memory after a chunk unloads. | 0.0 |
| `command handler` | Reads the console. | 0.0 |
| `pool-<n>-thread-1..4` | The file system's four worker threads (asynchronous file reads); busy at start (5.5 s of CPU each), idle after. | 0.0 |
| `FileSystemWatchService`, `Common-Cleaner`, `Finalizer`, `Reference Handler`, `Signal Dispatcher`, `Service Thread`, `Notification Thread`, `Monitor Deflation Thread` | The JVM's own. | 0.0 |
| `C2 CompilerThread0`, `C1 CompilerThread0` | The JIT compilers: 5.8 and 0.4 percent with a client connected, 1.5 to 2.8 and 0.3 otherwise. | see left |
| `ZWorkerYoung#0-7`, `ZWorkerOld#0-7`, `ZDirector`, `ZDriverMinor/Major`, `ZStat`, `ZUncommitter`, `RuntimeWorker#0-19` | Garbage collector workers (ZGC with 8 young and 8 old workers; `RuntimeWorker#0-19` are runtime helper threads that did no work). Up to 1.9 percent each while a client loaded the world. | small |

Findings for the server: (1) the whole simulation (zombies, world, packet handling) is **one thread**; the others are I/O and helpers. Zombie movement is not
done there at all (clients own zombies; protocol notes). (2) With a bot standing the server's total is about 3 percent of one core, with chunk loading
7 percent, with a real client plus a bot 12 percent (the ZGC workers are 5 of those 12). (3) There is no thread for the zombie population library: its calls
run on `main` (no thread named for it, none of the 3 native threads is busy). (4) Chunk reading, saving and re-lighting are three separate threads, not a pool. The
fixed pool of four is only the file reader. (5) A player's chunk download has a thread of its own per connection. (6) The only per-frame hand-offs seen are the
queues named above (every thread waits on a monitor or a queue, none polls with a spin except the client's two main threads below).

### Client (85 operating-system threads: 75 listed by the dump including the JVM's own, 10 native)

| Thread | What it does | Busy |
|---|---|---|
| game thread | The game thread: runs the game loop (input, world update, building the frame's draw list for the render thread), holding the context lock; ends each round with a yield, so it **spins** when the frame is early. | 91.1 percent |
| `main` (the process's first thread, running the render loop) | The render thread: owns the OpenGL context and runs the draw lists; takes a finished frame from the game thread in lock step (waits for the state to be ready), swaps. | 6.1 |
| unnamed native thread (tid next to the others, comm `java`) | Not in the Java dump; busy with the render thread; most likely the GL driver's own worker (unconfirmed). | 5.3 |
| `Lighting Thread` | Runs the native lighting library each lighting frame (paced by a frame sync at the lighting rate); waits for the main thread to take the result. | 14.7 |
| `World Streamer` | Loads and unloads chunks around the player; sleeps between rounds. | 0.3 |
| network receive thread | Receives from the network. | 0.4 |
| room and region worker, native path-finding worker, memory recycler | As on the server. | below 0.1 |
| `pool-1-thread-1..4` | The file system's four workers (about 8.7 s of CPU each at start). | 0.0 |
| `pool-2-thread-1..8` | Eight worker threads for texture-draw slot setup (idle after start, 0.03 s each). | 0.0 |
| native threads named after the game thread (eight, started from it) | Natives started by the game thread (audio and input libraries, probably; the sound is silenced); 1.8 s of CPU in total, idle in the window. | 0.0 to 0.1 |
| `JNA Cleaner`, `FileSystemWatchService`, JVM threads | As above. | 0.0 |
| `C2 CompilerThread0` | 9.2 percent (it compiles during play). | 9.2 |
| ZGC workers (8 + 8) | Idle in the window. | 0.1 each |

Findings for the client: (1) three threads carry the load: game (spinning, 91 percent), lighting (15), render (6 plus a driver thread). (2) Update and render are
**pipelined by a lock-step hand-over**: the render thread blocks until the game thread has finished the frame state; the game thread builds the next state
while the render thread draws. (3) Lighting is its own thread at its own rate (`performance` setting), with a hand-over to the game thread each result. (4)
Chunk streaming, region and path-finding workers are separate threads as on the server. (5) The two file-system pools are 4 threads (files) and 8 threads
(textures). (6) A client uses one thread per subsystem. Besides the two fixed pools the game's code has a work-stealing pool of (processors minus one) workers for short async jobs
(the lighting check, the ambient-sound emitters, the grid-stack recalculation: class E, source only); no worker of it was alive in either dump, so its cost is unmeasured.

### What the baseline copies

- Server: one simulation thread; a network receive thread; a chunk read, a chunk write and a chunk re-light thread; one chunk-download thread per player;
  a line-of-sight thread; a slow database writer (500 ms); a path-finding thread fed by tasks; a region worker; a world-memory recycler; a console reader; a
  file-reader pool of four.
- Client: game thread, render thread, lighting thread, world streamer, the same helpers as the server (network, region, path, recycler), file-reader pool of four and a
  texture pool of eight; a render hand-over in lock step.
- The extension (region-parallel simulation, `docs/design/architecture.md`) splits only the server's one simulation thread; the helper threads above stay.
- Unconfirmed: which native library owns the three native server threads and the one busy native client thread (not disassembled, by rule); the thread count
  of a loaded server with many players; the client under heavy zombie load.
