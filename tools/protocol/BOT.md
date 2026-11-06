# Bot player (`tools/protocol/bot.py`)

A client-less, reactive player for a dedicated server that speaks the stock multiplayer protocol (build 42.22): the
stock server today, `pz-net` later. It is a connection that behaves like a logged-in player, so the server loads the
map around it and runs the world. With nobody connected the stock server loads no chunk and simulates nothing (measured
for the benchmark runner), which makes a bot the cheapest way to give a server something to do: benchmarks, sim parity
scenarios and protocol tests need no game client, no display and no audio.

Python 3.11+, standard library only. Never starts a game client, never touches `~/Zomboid`. Packet layouts come from
`spec/protocol/` and the Python codecs (`packets.py`, `wire.py`); the character-creation structures, which no spec file
describes yet, are written by `charcreate.py` from what the stock client sends (see "Unspecified structures").

## Run it

```
# a server to talk to (private ports, scratch dirs; stop it with SIGTERM to its exact pid)
python3 tools/protocol/capture.py --serve-only --server-port 27410 --proxy-port 27412 --run-id mybot &

# one bot: log in, create a character, load the world, stay 60 s, leave
python3 tools/protocol/bot.py --port 27412 --user bot1 --duration 60

# the same bot with a character, a place to walk to, and a status file
python3 tools/protocol/bot.py --port 27412 --user ann --forename Ann --female --profession base:unemployed \
    --trait Brave --walk-to 10650,9410 --status-file /tmp/ann.jsonl --duration 30

# an input script (pzr-input/1 subset, see below) and a self-test
python3 tools/protocol/bot.py --port 27412 --user bot2 --script tools/protocol/bot_scripts/walk_square.json
python3 tools/protocol/bot.py --self-test            # or: python3 -m unittest tests/test_bot.py
```

Pointing the bot at the proxy port of `capture.py` records the whole session as an ordinary capture
(`.local/captures/<run-id>/datagrams.jsonl`, readable by `pktinspect.py` and `sessiondiff.py`).

## What the bot does

| Phase | Sends | Waits for | Spec |
|---|---|---|---|
| transport | RakNet open requests, connection request, new incoming connection | accepted | raknet-transport T2 to T4 |
| login | 1 login (bcrypt password field), echo of data set 0 (type 3, set 0) | 117 x regions, 43 connection details (decoded: map, start, server options), or 102 access denied | login-handshake L2, L3, L4, L7, L12 |
| saved characters | 4 for slot 0, 1, ... until "none" | 4 reply | L8 |
| queue | 2, then (optionally) 0 checksum | 2 reply "enter now" (waits while queued), 0 verdict | L9, L5 |
| requests | 194, 294, 218, then 43 for data sets 1 to 5, one after the other | the sets | L1.10, L4 |
| character | 5 create player (or none when slot 0 already has a saved character), 3 queue done | 5 reply: the **server-chosen position** | L10 |
| entry | 6 player connect (view range 13), 100, 187, 209, 210, 208, 13, 87 | 7 connected player | L11 |
| world | 41 chunk request lists (the 13 x 13 chunks around the player, the middle one first, 40 per list, 0.12 s apart), 216 chunk object state requests as chunks arrive | 40 chunk pieces, 42 "not required" | packets-first-set P3 |
| steady | 13 player update every 0.40 s standing, 0.20 s walking; 87 state changes when it starts or stops walking; chunk requests for the new chunks when it walks into another chunk | everything is acknowledged; connected pings answered; own pings every 5 s | P1, transport |

Reliable layer (`Link`): every datagram is acknowledged (ACK ranges, once per service pass), reliable datagrams not
acknowledged in 1 s are sent again (up to 10 tries), duplicates are dropped by reliable index, ordered channels deliver
in order, big messages are split in pieces of 1,432 bytes, a 8 MB receive buffer takes the chunk bursts. It is
single-threaded inside (one service thread per bot), so 20 bots in one process also work, but the benchmark runner uses
one process per bot to measure their cpu separately.

## Python API

```python
import sys; sys.path.insert(0, "tools/protocol")
from bot import Bot, LogTail, BotError

with Bot("127.0.0.1", 27412, "ann", forename="Ann", surname="Lee", female=True,
         profession="base:unemployed", traits=["Brave"]) as bot:      # connect() on entry, close() on exit
    bot.wait_for_world(timeout=120)              # the chunks asked for around the player have arrived
    print(bot.spawn, bot.online_id)              # (x, y, z) the server chose; the server's id for the player
    bot.walk_to(bot.x + 20, bot.y)               # non-blocking; at the walking speed (1.6 tiles/s)
    bot.walk_to_and_wait(bot.x, bot.y + 5)       # blocking, returns False on timeout
    bot.stand()
    bot.send_command("MyMod", "ping", {"n": 1})  # Lua client command (packet 198), the sendClientCommand path
    bot.send_packet(209, {"player_index": 0, "sneak": 0, "strength": 9, "fitness": 9})   # any client packet
    bot.run_script("tools/protocol/bot_scripts/walk_square.json")
```

| Call | Meaning |
|---|---|
| `Bot(host, port, user, password="", *, character=None, forename=..., surname=..., female=..., profession=..., traits=[...], region=..., hair=..., beard=..., view_range=13, checksums=None, request_chunks=True, update_idle_s=0.4, update_moving_s=0.2, walk_speed=1.6, keep_packets=0, log=None)` | One player. `character` takes a `charcreate.CharacterSpec`; the keyword arguments fill one. `password_hash` sends a given hash instead of hashing `password` |
| `connect(timeout)` / `close()` / `with` | Login to "fully connected" (phase `in_world`). Raises `BotError` on a refusal (`login refused: ClientVersionMismatch##...`), a kick, a closed connection or a timeout |
| `wait_for_world(timeout, chunks=None)` | True when `chunks` (default: all requested so far) have arrived. The server then keeps that area loaded for the bot |
| `wait_until(predicate, timeout)` / `sleep(s)` | Block while the service thread keeps the connection alive; they raise `BotError` if the connection ends |
| `walk_to(x, y)`, `walk_to_and_wait(x, y, timeout)`, `stand()` | Movement in straight lines at `walk_speed`; the player update and state packets follow what the stock client sends |
| `send_command(module, command, args)` | Lua client command; `args` may hold numbers, booleans, strings and nested dicts |
| `send_packet(type_id, body_or_dict, reliability=None, channel=None)` | Any client packet; a dict is encoded with the codec for (c2s, type id) |
| `run_script(script, strict=False)` | A `pzr-input/1` script (below); returns `{"ok","steps","failed_step","checkpoints"}` |
| `status()` | One status dict (see below); `counts`, `bytes_by_type`, `packet_rates(since, seconds)` count what the server sent by type id; `recent` keeps the last `keep_packets` packets (time, type, size) |
| attributes | `phase`, `x`, `y`, `z`, `spawn`, `online_id`, `chunks_loaded` (set of chunk coordinates), `chunk_bytes`, `clock_hour` (packet 106), `details` (decoded connection details), `regions`, `server_commands` (last 200 Lua commands from the server), `denied`, `kicked`, `link.stats` (datagrams, bytes, resends, duplicates, lost), `link.rtt_ms` |

**Observing the server.** The bot sees only what the server sends it. For what the server holds, read what the server writes:

```python
tail = LogTail("path/to/Logs/..._user.txt")            # the server's own logs (fully connected, disconnected, ...)
tail.wait_for(r'"ann" fully connected', timeout=30)

oracle = LogTail(cachedir / "Lua" / "pzr_bench_out.txt")  # JSON lines written by an oracle mod (tools/oracle_mod)
for row in oracle.json_lines(): ...                      # e.g. {"kind":"census","players":1,"zombies":0,"chunks":81}
```

`LogTail` remembers the end of a file when it is made and returns only lines written after that. A parity scenario is
therefore: start the oracle server with its scenario mod (`tools/oracle/run.py`, or the bench launcher), connect the
bot, `wait_for_world`, send the commands the scenario needs (`walk_to`, `send_command` to a mod's server-side Lua
command handler), then read the mod's JSON lines. `PzrBench.lua` with `workload = observe` and `census_every = N` writes
the `census` line (online players, zombies in the cell, loaded chunks around each player); a parity mod can write any other
state the same way. The `PzrBench.lua` census is the model.

### Status line

`status()` returns the shape of tool-formats section 2.6 plus bot counters (`format` `pzr-bot-status/1`):
`kind`, `ms`, `user`, `phase` (`connecting`, `login`, `queued`, `in_world`, `denied`, `kicked`, `closed`),
`world_loaded` (in the world with chunks), `player` (x, y, z), `hour`, `online_id`, `spawn`, `moving`, `target`,
`chunks_loaded`, `chunks_requested`, `chunks_pending`, `chunk_bytes`, `packets_in`, `zombie_lists`, `link`, `rtt_ms`,
`denied`, `kicked`, `closed`. `--status-file F --status-every S` appends one every S seconds (the benchmark runner reads the last).

## Scripts (pzr-input/1 subset)

`tools/protocol/bot_scripts/*.json` use the scripted-input format of [tool-formats](../../docs/dev/tool-formats.md) section 2.
The bot supports the steps that need no screen:

| Op | Bot behaviour |
|---|---|
| `wait` | Pause |
| `wait_for` | Conditions `world_loaded`, `player_near {x,y,z,radius}`, `hour_at_least` (from the server clock packets), `seconds_in_world_at_least` |
| `key`, `key_down`, `key_up` | Movement keys `w a s d` (and the arrows): north-west, north-east, south-east, south-west on the screen, the directions the stock client's keys moved the player in cap12; held keys add up |
| `log`, `checkpoint` | Print; record the position and the chunk count (no screenshot, no snapshot) |
| bot ops | `walk_to {x,y,wait?,timeout_s?}`, `stand`, `client_command {module,command,args}`, `wait_chunks {count?,timeout_s?}` (not in the shared format; another driver rejects them) |
| `click`, `mouse_*`, `scroll`, `text` | Skipped with a warning (an error with `strict`) |

## In the benchmark runner

Scenarios with a `[bots]` table (`idle_chunks`, `zombies_walking`, `players_bots`; see `tools/bench/README.md`) make
`bench.py` start N bot processes after the server's mod is ready, pinned to `--bot-cpus` (default 16-19), wait until each
has its chunks (and, for `players_bots`, has walked to its place), then warm up and measure as usual. The result has a
`bots` block (per bot: final phase, position, chunks, packets, link counters, cpu seconds in the window; the census
series), and checks that all bots stayed connected, the server loaded the chunks and the zombie count is what the
scenario says. Bot processes are excluded from the "background load" figures and stopped by exact pid.

## Unspecified structures (what the bot guesses)

The create-player request holds three saved structures (description, worn clothing, visual) that
`spec/protocol/login-handshake.md` L10 leaves open. `charcreate.py` writes them from the three stock requests of captures
cap10, cap11 and cap12; it re-encodes all three byte for byte (tested when the captures exist). The stock server
accepted the result with other names, professions and sexes. Fields it cannot explain keep the placeholder names
(`unknown_*`) and the observed values; the question is in `spec/QUESTIONS.md` (protocol.login.charcreate.001).
The create-player answer holds the position at byte 11 (three f32).

## Limits

- **Not a client.** The bot does not simulate zombies, vehicles, animals, inventory, health, weather, skills, chat or
  map objects. The stock server leaves the movement of zombies to the client that owns them (packet 55 assigns them,
  packet 46 carries the owner's simulation), so zombies around a bot are created and synchronised but stand where the
  server put them; they do not walk to it, attack it, or take damage unless a script sends the packets.
- **Packets it does not read.** Zombie lists, animal updates, object changes and the like are counted by type id and
  size but not decoded (no codec); chunk contents are counted, not inflated.
- **Movement is checked by the stock server** (2026-11-05, [anti-cheat](../../spec/protocol/anti-cheat.md) S1 to S3): it measures speed itself and
  kicks a bot that moves faster than 20 tiles per second at the fourth count; keep scripted walks under about 12 tiles per second and avoid jumps above 15 tiles
  (a bot that stands still after one 60-tile jump is counted three times; two such jumps within 150 s kick it). The bot walks in straight lines, ignoring walls, at
  1.6 tiles per second; long walks across the map load many chunks on the way.
- **Teleports.** A server-side teleport (packet 223) is not handled; the bot keeps reporting its own position.
- **Login.** Password hashing needs the system `libcrypt.so.2`; without it a fixed 60-character hash is sent (accepted
  on first login only). Authentication type 1 only, no Steam, no second factor. The checksum packet is sent only with
  `--checksums` or `--checksums-from CAPTURE`: the stock server let a bot in without it (see findings).
- **One character slot** (0 by default); a user whose saved character exists is resumed without creation.
- Everything is single-machine and loopback; timing figures are for a local server.

## Combat, item and chat packets (2026-11-05)

`tests/oracle/ownership/net_run.py` drives bots through a logging proxy against a scratch stock server and sends packets the bot itself never sends:
hit reports (152) and zombie bite reports (159), item transactions (120), equip (19), vehicle enter and exit (81, 82), chat lines (272), whispers (274) and slash
commands (113), all built with `tools/protocol/packets.py` and `packets_second.py`. Use `bot.send_packet(type_id, dict)` with the delivery from `spec/protocol/packet-ids.tsv`
(`net_run.NetRun.send` reads it). A bot's own online id is overwritten when another player connects (`online_id` then reads None): read it from the server instead.
