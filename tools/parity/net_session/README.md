# Harness net_session

Exact-tier harness for the client side of `pz-net` (roadmap step 7.1 and the start of milestone M3 "Join"; ledger rows
`net.transport.*`, `net.login.*`; specs `spec/protocol/raknet-transport.md`, `login-handshake.md`,
`checksum-and-loss.md`). It joins a REAL stock dedicated server with the Rust `ClientSession` and with the Python bot
(`tools/protocol/bot.py`) and compares what the server sent each of them.

## What runs

```
cargo build -p pz-net --release --example net_session_probe
python3 tools/parity/net_session/drive.py --out .local/engine/net_session
python3 tools/parity/net_session/compare.py
runner:  python3 tools/parity.py run net_session
check:   python3 tools/parity/net_session/compare.py --self-test
```

`drive.py` runs behind `tools/oracle/resource_guard.py run` (one server slot, 8 GB free memory, a hard deadline;
a stock server takes about 3 GB). Inside the guard it starts ONE stock server with `tools/protocol/capture.py
--serve-only --no-proxy` (scratch cache directory under `.local/scratch`, private UDP port 27650 and 27651, no Steam,
headless so no audio device is opened), runs the Rust probe (`crates/plugins/runtime/net/examples/probe`, user `rsplayer`) and then the
Python bot (`python_side.py`, user `pyplayer`), each for 20 seconds in the world, and stops the server with SIGTERM to
its process group and then by exact group id. No game client is started; nothing touches `~/Zomboid`. Reports:
`{engine_out}/net_session/{rust,python}.json` (format `pzr-net-session/1`), `server.log`, `meta.json`, client logs.

## What is compared

Both clients log in the same way (user and password differ, the character is a man named Bot Walker, view range 13) and
ask for the same 13 x 13 chunks. `compare.py` requires:

- both reached the world, none was denied or kicked;
- **0 decode errors** (the packet codecs of each side), 0 undecodable datagrams or messages;
- equal spawn regions and connection details (map, player limit, mods, number of server options);
- equal counts for the packet types of the login script and the world state sent on entry (`[compare]
  deterministic_s2c` in `scenario.toml`) and for the download parts (id 43: connection details and data sets 1 to 5);
- the same order of first appearance of those types;
- every chunk asked for arrives (at least 97 percent by the end; the ones in flight are not counted).

Types that depend on where the server put the player or on time (zombie lists, chunk objects, clock and climate syncs) are
counted and decode-checked but their counts are not compared.

## BLOCKED

`compare.py` exits 3 (the runner shows BLOCKED, no pass is recorded) when `.local/config.toml` has no oracle install, the
install lacks `start-server.sh`, the guard gives up waiting for a slot or memory (exit 75), or the driver never ran.
If the server ran and a client wrote no report, the harness FAILS.

## Companion tests (no server needed)

`cargo test -p pz-net` replays recorded server traffic into the state machines (they skip when `.local/captures/` lacks the
capture): `tests/replay_transport.rs` (cap12: offline requests byte for byte, connected handshake, every datagram acknowledged
within the 10 ms window, pings and pongs, packet counts equal to the Python reference), `tests/replay_session.rs` (a Python bot
run `net-20261105T001105Z-9762e3`: the login script, chunk lists and every packet byte for byte; cap12: the stock client's
script including the checksum report; probe-login: a refused login), `tests/lossy_link.rs` (loss, duplicates, reordering,
resends, timeouts), `tests/handshake.rs` (scripted server).
