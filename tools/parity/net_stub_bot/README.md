# Harness net_stub_bot

Exact-tier harness for the server role of `pz-net` (roadmap step 7.2, milestone M3 "Join"; owner decision 2026-11-05: try a
vanilla client against a server of ours early, with no game logic). It starts the **replay stub server**
(`crates/plugins/runtime/net/examples/stub_server`, `net_stub_server`) on a private UDP port and logs two clients into it over real UDP: the
Rust `ClientSession` (`net_session_probe`, 20 s in the world) and the Python bot (`tools/protocol/bot.py`, 30 s in the world).

The stub has **no world and no simulation**. Everything a client is sent that comes from a world (connection details, spawn
regions, saved player, entry world state, chunks) is played back from recorded stock-server traffic: `tools/protocol/replay_content.py`
turns captures `cap12` (and `cap11`, `cap10` for more chunks) into `.local/golden/net_replay/` (class B data, never committed).
The code is `pz_net::replay_content`; the world and the simulation replace it behind the `ServerContent` trait.

## What runs

```
cargo build -p pz-net --release --example net_stub_server --example net_session_probe
python3 tools/parity/net_stub_bot/drive.py --out .local/engine/net_stub_bot
python3 tools/parity/net_stub_bot/compare.py
runner:  python3 tools/parity.py run net_stub_bot
check:   python3 tools/parity/net_stub_bot/compare.py --self-test
```

Port 27700 on 127.0.0.1. No game process is started (no memory guard needed); nothing touches `~/Zomboid`. The stub is stopped
with SIGTERM to its own process group and then SIGKILL of that exact group.

## What is judged

- both clients reached the world and stayed there (not denied, kicked or closed) for their whole time;
- 0 decode errors and 0 bad datagrams on the clients; the server logged **0 decode errors and 0 unexpected packets**;
- the server accepted two logins and put two players in the world;
- the data sets have the sizes of the recorded session (133,350 bytes for set 0, 4,010, 2, 13,380, 5, 3,922), the connection
  details 137 options, four spawn regions;
- each client received 97 percent or more of the 169 chunks it asked for;
- the clock sync (106) came at least twice in the bot's 30 s.

Packets the stub knows but cannot answer (zombie requests, animal requests, Lua commands, item requests, ...) are counted in
`server.json` (`unanswered`) and listed in the summary. They are the stub's next work items, not failures.

## BLOCKED

`compare.py` exits 3 when the replay content is missing and the stock-client capture it is made from is not on this machine, or
when the examples were not built.
