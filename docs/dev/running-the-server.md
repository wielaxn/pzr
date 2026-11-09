# Running the server

`pz-server` (`crates/apps/server`) is the dedicated server: one app made of the simulation plugins (world, items, actors,
zombies with their population, nav, vision, climate, time), the settings plugin, the net plugin (the vanilla backend, UDP), the save plugin
when a save folder is named, the audio plugin with no device (so it is silent), and the Lua plugin when asked for. It ticks at the server
rate, 10 a second, on the scheduler's fixed run loop. The examples below use the `-p pz-server@0.1.0` spelling (the lock file holds another package of that name). Run the commands in `crates/` or with `--manifest-path crates/Cargo.toml`.

What the clients see is the recorded world of the replay stub (`.local/golden/net_replay`, prepared by `tools/protocol/replay_content.py`):
building the connection details, the chunk streams and the player from the world's own resources needs packet writers that do not exist yet
(ecs.md section 39, "Left" 1; section 45 lists what else is missing). The simulation underneath runs, but no client is a character in it yet.

## Start it

```
cargo run --release --manifest-path crates/Cargo.toml -p pz-server@0.1.0 -- --port 16261
cargo run --release --manifest-path crates/Cargo.toml -p pz-server@0.1.0 -- --help
```

The game install is read from `[install] oracle` of `.local/config.toml`, or `--install DIR`. The server prints `listening ADDRESS` when the
socket is open. Use a scratch folder for anything it writes; the server never looks at `~/Zomboid`.

| Option | Meaning |
|---|---|
| `--bind IP`, `--port P` | where to listen (default 127.0.0.1:16261; port 0 picks a free one) |
| `--settings FILE`, `--set KEY=VALUE` | the engine settings file and command-line settings (`docs/design/engine-settings.md`); also the stock's options for the run, `--set option.server.NAME=VALUE` and `--set option.sandbox.NAME=VALUE` |
| `--cache-dir DIR`, `--servername NAME` | the stock's cache folder and the server name in it (default `servertest`): `Server/NAME.ini` (the server options) and `Server/NAME_SandboxVars.lua` (the sandbox variables); a file that is missing is the stock's defaults. Without `--cache-dir`: `PZR_CACHE_DIR`, else `cache_dir` of the `[paths]` table of `.local/config.toml`, else no folder and the stock's defaults; the real `~/Zomboid` is never read by itself, name a scratch copy. What the engine reads of them today: `docs/design/engine-settings.md`, "Sandbox options read by the engine today" |
| `--save DIR` | a world save folder (`map/` and `WorldDictionary.bin`): its chunk files are read, and the dirty chunks are written back |
| `--save-every SECONDS` | also save on a timer; without it a save happens on SIGUSR1 and at shutdown |
| `--content DIR`, `--missing-chunk MODE`, `--max-players N` | the recorded content to serve, what to do with a chunk it lacks, the player limit |
| `--random-seed N` | the seed of the world's random streams |
| `--lua`, `--lua-list FILE` | boot the shipped Lua of the install (needs the install; `.local/lua-api/surface.txt` gives it its API) |
| `--ticks N` | headless: N ticks back to back on a simulated net clock, no socket, then stop (tests and benches) |
| `--seconds N` | stop after N seconds |
| `--report FILE`, `--events FILE` | a JSON report every second and at the end (the net counters of the harnesses, plus `server_ticks`, `saves`, `lua_files_loaded`); one JSON line per net event |

The command line is read with `clap` (`--help` lists every flag). SIGINT and SIGTERM (`pz-time`'s `Signals`) stop it cleanly after the tick that is running (exit status 0; a save is made first when `--save` is given). SIGUSR1 asks
for a save.

## Play on it

```
cargo run --release --manifest-path crates/Cargo.toml -p pz-client@0.1.0 -- --connect 127.0.0.1:16261 --user ann --password secret
```

The new client logs in with the net plugin's client session, simulates its own player (the gaits, the collision with the map of the install, the animation) with W A S D, reports the simulated place to the server, and follows it with the camera
([running the client](running-the-client.md)). A stock game client joins too: it logs in, enters the game and stays connected
(`python3 tools/parity.py run net_server_app`, below).

What `pz-server` would need to hold the connected player (not built: the client side is, D093): a character entity made when a client enters the
world (at the place the create-player answer gave), with the `LocalPlayer`-less remote form of the player components; a system of the Net stage
that applies the reported place (packets 13 and 14: place, facing, move direction, speed, the walk variables, flags) to that entity, with the
speed check of anti-cheat S1 (a sample a second, 20 squares a second, a count and a kick at the limit); the state packets (87) written to its
action state; the relay of both to the other clients that can see it (spec sync-player S2); the server-owned parts (body stats, items, the
zombies' owners) that the client does not simulate; and the chunk streams from the world's own squares, so that the client can collide with the
squares the server holds and not with the install's map.

## Test it

```
cargo test --manifest-path crates/Cargo.toml -p pz-server@0.1.0                    # options, a headless run, a save at shutdown, a login over UDP and SIGTERM
python3 tools/parity.py run net_server_app                                    # the stock client against the server app, 60 s in the game
```

`net_server_app` reuses the driver and the judge of `net_stub_client` with the server app in the place of the stub example
(`tools/parity/net_server_app/run_app.py`). It needs the stock client, Xvfb-less
gamescope, 8 GB of free memory and the client lock, and is blocked where they are missing.
