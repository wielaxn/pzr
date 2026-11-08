# Harness net_stub_client

Smoke harness for the server role of `pz-net` (roadmap step 7.2, milestone M3 "Join"; owner decision 2026-11-05: test a vanilla
client against a server of ours early, with no game logic). It starts the **replay stub server**
(`crates/plugins/runtime/net/examples/stub_server`) on a private UDP port and the **stock game client** hidden in a headless gamescope, joined
to it with the autojoin client mod (`tools/oracle_mod/client_mods/pzr_autojoin`, the Join button's own call), and measures what
the client does.

The stub has no world and no simulation. Its content is recorded stock-server traffic (see harness `net_stub_bot`).

## What runs

```
cargo build -p pz-net --release --example net_stub_server
python3 tools/parity/net_stub_client/drive.py --out .local/engine/net_stub_client
python3 tools/parity/net_stub_client/compare.py
runner:  python3 tools/parity.py run net_stub_client
check:   python3 tools/parity/net_stub_client/compare.py --self-test
```

`drive.py` waits until 8 GB of memory is available (the stock client is about 5 GB) and takes the shared client lock
`.local/client.lock` (flock, one stock client at a time). The client runs with a scratch profile under `.local/scratch`
(never `~/Zomboid`), renders on the GPU inside `gamescope --backend headless` (nothing on any desktop) and is silenced as in
`tools/protocol/capture.py`, whose helpers are imported: private runtime directory with no route to the sound server, null
audio backends, all volumes 0; an audio stream of the client on the real sound server kills the run. The terms-of-service
flag is written into the **scratch** profile only (owner decision 2026-11-03, `tools/oracle/README.md`).

## What is measured and judged

`client.json`: connected (the client's `OnConnectionStateChanged Connected`), login passed (the client finished loading),
in game, seconds in the game (60 needed), the client's exit status, disconnect and error lines of the client log, Lua errors of
our own oracle mods (`tools/oracle/lua_errors.py`, must be 0), audio streams seen (must be none), screenshots (`shot_*.png`,
class B data, never committed). `server.json`: the stub's counters; **0 decode errors and 0 unexpected packets** are required.

The client packets the stub knows but cannot answer are listed in the summary and in `server.json` (`unanswered`): they are
the stub's next work items, not failures. The error lines the client logs on every start (font pages, fluid container names,
audio output device in a hidden session) are not caused by the server; the file shows them for completeness.

## BLOCKED

`compare.py` exits 3 when the oracle install or the client tooling is missing, the replay content cannot be prepared (the
stock-client capture is missing), the stub was not built, or 8 GB of memory did not become available in time.
