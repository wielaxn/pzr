# Spike 2.3: capturing client and server traffic

Role: harness author, Track C (observation only). Date: 2026-11-03. Roadmap step 2.3 in [roadmap](../roadmap.md).

Question: can we capture the traffic between the stock client and the stock no-Steam dedicated server, and what is
the transport?

Short answer: **done. A full stock-client session was captured through the proxy.** The stock server speaks
standard RakNet (protocol 6) over one UDP port; the stock client connected through the logging proxy, logged in,
created a character, loaded the world, and walked for 60 s while the proxy recorded 3,727 datagrams (1.6 MB). The
transport is plain RakNet framing with no transport encryption; some bulk game packets carry a zlib stream. Game
payload layouts are not decoded here (that is spec work for step 7.1). Client authority over state is still not
measured.

## What was built

| Path | What |
|---|---|
| `tools/protocol/proxy.py` | UDP forwarding proxy, one upstream socket per client address, every datagram logged as a JSON line (`seq, ts, mono, dir, client, len, hex`) to `<out>/datagrams.jsonl`, totals in `proxy.json`. Standard library only. |
| `tools/protocol/capture.py` | Runner: stock server on a scratch cachedir, proxy, the client lock, stock client (`-nosteam`, scratch cachedir, scratch `user.home`) with the auto-join mod, screenshots, clicks through the new-character screens, walks in game, clean shutdown of everything. Display route: `--gpu` (default; client inside a headless gamescope compositor on the NVIDIA GPU, nothing on the desktop) or `--software` (Mesa llvmpipe on a private Xvfb). `--no-client` and `--serve-only` start only server and proxy. Output in `.local/captures/<run-id>/`. |
| `tools/protocol/analyze.py` | Summarises a capture at the RakNet framing level (counts by packet class, sizes, split packets, reliability, entropy and zlib checks). |
| `tools/protocol/probe.py` | Sends only the public RakNet offline messages (unconnected ping, open connection request 1 with protocol versions 0..12) and prints how the server answers. |
| `tools/protocol/handshake.py` | A hand-written RakNet client that walks the public connection handshake (request 1 and 2, framed connection request, ACKs, new incoming connection, connected pongs) and logs every reply. Sends no game packets. |
| `tools/oracle_mod/client_mods/pzr_autojoin/` | Client-side Lua mod: calls the same function the Join dialog's Connect button calls (with the address from `<cachedir>/Lua/pzr_autojoin.txt`), then presses Next on the two new-character screens through their own handlers, and prints `[pzr_autojoin]` progress lines (connection state events, game start). Lives under `tools/oracle_mod/` because Lua files are only allowed there. |
| `tools/oracle/run.py` | One line changed: the oracle mod copy now ignores `client_mods/`. |

## Server side (measured)

Started with the logic of `tools/oracle/run.py` (scratch cachedir, `start-server.sh`, `-nosteam`, ini with
`DefaultPort=16261`, `UDPPort=16262`, `Mods=` empty). Ready in about 25 s (`*** SERVER STARTED ****`, "server is
listening on port 16261", "Initialising RakNet...").

`ss -ulnp` for the server process: **one socket, UDP 0.0.0.0:16261. Nothing else**: no second UDP port (`UDPPort`
16262 is not opened without Steam), no TCP listener (`RCONPort=27015` stays closed while `RCONPassword` is empty), no
Steam query port. The natives loaded are `libRakNet64.so` and `libZNetNoSteam64.so` (names only; no disassembly).
There is nothing on the wire except that one UDP port, so a single-port forwarding proxy sees everything.

## Transport (measured with `probe.py` and `handshake.py`, public layouts only)

Layouts used: [minecraft.wiki RakNet](https://minecraft.wiki/w/RakNet), [wiki.bedrock.dev RakNet](https://wiki.bedrock.dev/servers/raknet),
[MFDGaming documentation](https://github.com/MFDGaming/MinecraftRakNetDocumentation),
[wiki.vg Raknet_Protocol](https://wiki.vg/Raknet_Protocol) (unreachable from here, cited from the search result).
Candidate open-source reference: [facebookarchive/RakNet](https://github.com/facebookarchive/RakNet) (4.081, archived;
its README names an Oculus VR copyright and a LICENSE and PATENTS file; the licence text was not read here, so check it
before relying on it) and SLikeNet. Whether the game's library is exactly 4.081 is not determined.

| Observation | Result |
|---|---|
| Offline-message magic `00ffff00fefefefefdfdfdfd12345678` | present in every offline reply |
| Unconnected ping (0x01) and open-connections ping (0x02), 33 bytes | answered with UNCONNECTED_PONG (0x1c), **33 bytes, no server-info string** (the game's server browser data does not travel here without Steam) |
| Open connection request 1 (0x05), protocol byte 0..12 | only **protocol byte 6** is accepted (reply 0x06, 28 bytes, security flag 0, MTU echoed: 1464 for a 1436-byte request); every other value gets INCOMPATIBLE_PROTOCOL_VERSION (0x19, 26 bytes) that names version 6. That is the RakNet 3.x/4.x protocol version (to be checked against the public source) |
| Request 2 (0x07) to reply 2 (0x08, 35 bytes) | layout as documented (server address, MTU, client GUID); no cookie, no security |
| Datagram header after the handshake | `0x84` + 3-byte little-endian datagram number, then frames; ACK is `0xc0`, record count (u16 BE), single flag, 3-byte number. Matches the documented layout with 24-bit indices. NAK `0xa0` not seen |
| Frame layout | reliability in the top 3 bits of the flags byte, 16-bit bit length, 24-bit reliable index, ordered index plus channel byte for the ordered types, as documented. Seen: unreliable (0), reliable (2), reliable ordered (3) |
| Connected handshake | CONNECTION_REQUEST (0x09, reliable) answered by an ACK and CONNECTION_REQUEST_ACCEPTED (0x10, reliable ordered, 96-byte payload), then our NEW_INCOMING_CONNECTION (0x13); the server accepted it with no password |
| Keep-alive | server sends connected pings (0x00 plus 8-byte time) about every 5 s, unreliable and reliable; pongs are answered; server resends a reliable datagram until it is ACKed (seen when a test client did not ACK) |
| Garbage and wrong-magic datagrams | silently ignored (no reply) |
| Game-level data | after the connection the server sent, unprompted, reliable frames whose first payload byte is 0x86 (RakNet's first user-packet id); first at about 3.7 s (12-byte payload), then 12 to 150-byte payloads every 5 to 10 s. Contents not decoded |

Verdict on transport: **stock-looking RakNet (protocol 6)**: offline messages, connection handshake, datagram and
frame formats, ACKs, pings and reliability types all match the public documentation, and a Python client with no game
code got through the handshake. The game's own packets ride in user-packet frames (0x86). Largest datagram observed:
1436 bytes (padded request 1 from the probe; MTU probing), 110 bytes for the accept packet. Real game datagram sizes are not
measured because no client session was captured.

## Datagram-level handshake (from the proxy capture of `handshake.py`, session at 127.0.0.1)

| t (s) | dir | bytes | what |
|---|---|---|---|
| 0.00 | c2s | 1372 | 0x05 open request 1, protocol 6, zero padded |
| 0.00 | s2c | 28 | 0x06 reply 1, MTU 1400 minus headers echoed |
| 0.00 | c2s | 34 | 0x07 open request 2 |
| 0.00 | s2c | 35 | 0x08 reply 2 |
| 0.00 | c2s | 28 | datagram 0, reliable frame, 0x09 connection request |
| 0.00 | s2c | 7 | ACK for datagram 0 |
| 0.01 | s2c | 110 | datagram 0, reliable ordered frame, 0x10 connection accepted |
| 0.01 | c2s | 7 and 104 | ACK; datagram 1 with 0x13 new incoming connection |
| 0.01 | s2c | 16 | datagrams 1 and 2: connected ping |
| 3.66 | s2c | 22 | first 0x86 user-packet frame (reliable) |
| 10.96 | s2c | 162 | larger 0x86 frame |

So the handshake is 5 offline and framed round trips (about 10 datagrams) and finishes in about 10 ms on loopback.

## Client side

### What works

- The stock client (`jre64/bin/java ... zombie/gameStates/MainScreenState -nosteam -cachedir=<scratch>`, classpath and
  arguments from `ProjectZomboid64.json` with `-Dzomboid.steam=0`) starts under Xvfb with Mesa llvmpipe (OpenGL 4.6),
  loads textures and Lua in about 60 s, and shows the version 42.22.0 main menu. `~/Zomboid` was not touched
  (checked by timestamps); `-cachedir`, `-Duser.home` and `-Djava.io.tmpdir` point into `.local/scratch/`.
- Joining: the client has no documented command-line direct connect. The shipped Lua has an invite hook
  (`+connect ip:port` via an event), but the supported route is a Lua call. The Join dialog's Connect button calls a
  connect method on the connect screen with user, password, address, port and a hash flag; the engine function behind
  it is `serverConnect(user, password, ip, localIP, port, serverPassword, serverName, useSteamRelay, doHash, authType, "")`.
  The mod calls the screen method, listens to `OnConnectionStateChanged`, `OnConnected`, `OnConnectFailed` and
  `OnGameStart`, and presses Next on the profession and appearance screens (the engine does the rest). The mod was
  confirmed loading and running in the client (its heartbeat lines appear), but never got to connect because of the
  dialog below.

### Full session (run `cap12`, GPU route)

Flow seen in the client log and the capture (times from the first datagram):

| t (s) | what |
|---|---|
| 0.00 | open request 1 (MTU probe), reply 1, open request 2, reply 2; connection request, accepted, new incoming connection; first game packet (the login: 90 bytes, the login name is readable in it) |
| 0.06 | server answers with one 16.8 KB packet (sent as split frames) and a 1 KB packet; client replies with a 5-byte packet |
| 0.1 to 20 | quiet apart from pings, 5-byte exchanges and one 3-byte request/answer at 3.3 s; the client is on the spawn, occupation and appearance screens |
| 22.9 | client finishes the character screens; a short run of 5-byte client packets answered by 1 KB packets (23.2 to 25.2 s); 107-byte client packet at 23.5 s |
| 24.4 to 26 | client sends a 3-byte request, the server answers with a 439-byte packet; the client sends its 807-byte character packet (25.4 s; sent again at 27.0 s) |
| 26 to about 60 | world load: the server streams 400 to 1000-byte packets (many at the maximum payload size, some split into up to several frames), bursts of 60 and 144-byte packets in pairs, 150 KB to 440 KB per 10 s |
| about 100 | client "Click to Start", in game (about 60 s hold with the player walking a square; the client log says game loading took 7 s) |

Totals for the whole proxy capture (103.8 s from the first to the last datagram, `.local/protocol/session1/summary.json`):

| Quantity | Client to server | Server to client |
|---|---|---|
| Datagrams | 1,137 | 2,590 |
| Bytes (UDP payload) | 62,212 | 1,534,674 |
| Mean / max datagram | 54.7 / 1,464 | 592.5 / 1,457 |
| ACK datagrams | 628 | 465 |
| Frames: reliable ordered / reliable / unreliable | 256 / 218 / 69 | 2,114 / 1,485 / 298 |
| Game packets inside frames (first byte 0x86) | 492 | 3,730 |

- Whole capture: 4,222 game packets, all with first byte 0x86; no NAK; one offline handshake; 25 connected pings each
  way (5 s apart); 189 split frames forming 72 split packets (all server to client; the client sent none);
  datagram sizes: 1,919 of at most 100 bytes, 295 up to 500, 816 up to 1,000, 697 over 1,000.
- The byte after 0x86 is 0 for 3,961 of 4,222 packets and 1 for the other 261; the byte after that varies by packet and is
  probably the game's packet type (observed values only, not decoded). Largest by volume, server to client:
  type 0x28 (828 packets, 635 KB), 0xc7 (452 packets, 218 KB), 0x3e (237 packets, 133 KB), 0x7d (215, 66 KB),
  0x2b (155 packets, 157 KB), 0xa7 (37, 87 KB). Client to server: 0x0d (156 packets, 7 KB), 0x3d (71), 0x57 (64),
  0xd8 (51), 0x29 (31 packets, 12 KB), 0x2e (23, 16 KB).
- Encryption: none at the transport level. The login name appears in clear in client datagrams, no security flag in the
  handshake, and most payloads have low byte entropy (mean 4.4 bits per byte over all game payloads).
- Compression: present in places. In type 0x28 packets, 596 of 814 payloads of 60 bytes or more contain a zlib stream
  starting 27 bytes into the payload (about 3 to 1; entropy of that type averages 7.7 bits per byte). Other types
  looked uncompressed at the whole-payload level. The 16.8 KB login answer is split and not yet examined.
- Startup oddity: the client opened no audio stream on the owner's sound server (`audio_streams_seen` is empty, the
  owner's sink-input list is unchanged before and after).

Re-run with `python3 tools/protocol/analyze.py .local/captures/cap12`.

### Blockers found, in the order met

1. **Xvfb had no GLX configs.** `glxinfo`: "couldn't find RGB GLX visual or fbconfig"; the client:
   `GLFW_API_UNAVAILABLE: GLX: No GLXFBConfigs returned`. Cause: the system Mesa (26.2.3) needs `libLLVM.so.22.1`, but
   this machine has only LLVM 21 and 23 (partial upgrade), so llvmpipe cannot load. Symlinking another LLVM fails on
   symbol versions. Workaround that works: extract `libLLVM.so.22.1` from the matching `llvm-libs-22.1.8` package
   already in the local pacman cache (`tar --zstd -xf /var/cache/pacman/pkg/llvm-libs-22.1.8-2-x86_64_v4.pkg.tar.zst
   usr/lib` into `.local/protocol/llvm22/`) and put that directory on `LD_LIBRARY_PATH` for Xvfb and the client only.
   Nothing on the system was changed. With it `glxinfo` reports llvmpipe, OpenGL 4.6.
2. **Terms of service and privacy dialog on a fresh profile.** The client stops there; the profile flag is
   `termsOfServiceVersion=1` in the scratch `options.ini`. Accepting is an agreement on the owner's behalf, so it is
   **not** done by default. `capture.py --accept-tos` writes the flag; the owner approved passing it for the
   scratch profile on 2026-11-03 (that is how `cap1` to `cap12` ran). Disclosure:
   before this was clear, one earlier throwaway run (a 5-minute scratch profile, no network traffic captured) had the
   Accept button clicked with xdotool; that profile was deleted and nothing persists. After that I did not accept it
   again.
3. **Default mods reset.** A fresh profile resets `mods/default.txt` to empty unless `mods/reset-mods-42_00.txt`
   exists; the runner creates that file so the auto-join mod stays active.
3b. **Software rendering is far too slow.** Under Xvfb with Mesa llvmpipe the client took minutes per step and
   hung the run for hours. The owner allowed the GPU as long as nothing shows on the desktop, so the default route
   is a headless gamescope compositor (client on the NVIDIA GL driver, window only inside gamescope; the game's own
   window is screenshotted, because gamescope's X root stays black). Menu load drops to seconds and the world load
   to 7 s. The route is the one `tools/oracle/screens.py` already used.
3c. **The client died (SIGKILL, about 0.1 s after the intro video started) once past the terms dialog.** Cause
   found by elimination: no working OpenAL device (OpenAL Soft logs that it could not connect to PipeWire and then
   the process was killed; a private PipeWire with a null sink fixed it too). The fix that needs no sound server at
   all is the OpenAL null backend (`ALSOFT_DRIVERS=null`), now part of `silent_audio_env`.
3d. **Lua tick events stop after connect.** On the new-character screens and the loading screen none of
   `OnRenderTick`, `OnFETick` or `OnPostUIDraw` fires, so the auto-join mod cannot press Next from Lua after the
   connection state change. `capture.py` does it from outside: it clicks the Next button (bottom right) every 6 s
   once the log shows the Connected event, then one click on the "Click to Start" screen and one on the survival
   guide's Close button. A click only registers if the pointer first moves onto the button and the press is held
   for a moment (an instant `xdotool click` is ignored); `OnGameStart` is also not logged by the mod, so the
   runner treats the client's "game loading took" line as the sign that the world is loaded. Movement is real key
   presses (W, D, S, A held 2.5 s each).
4. **Sound.** The client reaches the owner's real PipeWire/PulseAudio server even under Xvfb: `PULSE_SINK` is ignored
   (FMOD passes the default sink by name, measured: a client stream appeared on the real sink). Disclosure: during the
   earlier throwaway run (about 5 minutes at the main menu with default volumes) and for about one second of the next
   run (killed by the stream check) the client had a stream on the real sink; I did not touch any other stream. The
   launcher now (and for every future client start) uses: all volume options 0 and `voiceEnable=false` in the scratch
   `options.ini`; a private `XDG_RUNTIME_DIR` with no pulse or pipewire socket, an unreachable `PULSE_SERVER`, no
   autospawn, `ALSA_CONFIG_PATH` with null devices, a dummy D-Bus address; and a check every 0.25 s that no sink-input
   or source-output of the client's processes exists (the client is killed and the run fails if one does). Result:
   FMOD logs "Error initializing output device" and the game carries on silently; a 110 s run showed no stream and
   the owner's five existing streams were untouched. No null sink is created (nothing to unload). The server process
   does not initialise audio.

## Commands

    # one-time: software GL needs a matching LLVM (see blocker 1)
    mkdir -p .local/protocol/llvm22 && cd .local/protocol/llvm22 && tar --zstd -xf \
      /var/cache/pacman/pkg/llvm-libs-22.1.8-2-x86_64_v4.pkg.tar.zst usr/lib

    # transport probes without a client (server + proxy up, then probes through the proxy)
    python3 tools/protocol/capture.py --run-id hs1 --serve-only &        # stop with kill -TERM <pid> (not SIGINT: background jobs ignore it)
    python3 tools/protocol/probe.py --port 17261
    python3 tools/protocol/handshake.py --port 17261 --listen 25 --out .local/captures/hs1/handshake.json

    # full client capture (GPU route; needs .local/client.lock, waits up to 10 min; --software for the Xvfb route)
    python3 tools/protocol/capture.py --accept-tos --hold 60 --timeout 420 --server-port 16461 --proxy-port 17461
    python3 tools/protocol/analyze.py .local/captures/<run-id>

The default ports 16261 and 17261 are often taken by other agents' servers; pick free ones as above.

Runs and outputs: `.local/captures/cap12` is the full session (copy in `.local/protocol/session1/` with
`summary.json`; `cap1` to `cap11` are the failed and partial attempts described above). `.local/captures/probe-direct` (probe against the bare server), `probe1`, `hs1` (proxy capture of
the handshake, 390 datagrams), `run1` (first client run, no traffic), `audio1` and `audio2` (silencing checks, no
traffic). All game processes, Xvfb and the proxy were stopped after every run (`pgrep` empty).

## Feasibility verdict for 7.1 (`pz-protocol` from captures)

- **Transport: feasible.** One UDP port, standard RakNet protocol 6, standard datagram and frame formats. Our server
  can implement the offline handshake and reliability layer from public documentation and talk to the stock client,
  and our client can already connect to the stock server (the handshake script did). Whether to use an open-source
  RakNet as a reference or write the reliability layer ourselves is a licence question for later.
- **Capture method: feasible and working.** A userspace UDP proxy sees all traffic; no root is needed; a full
  session is one command.
- **Game payloads: counted, not decoded.** Every game packet starts with 0x86; per-type counts, sizes and the
  login-to-world timeline are above. Field layouts need the spec-writer role and the captures
  (`.local/protocol/session1/datagrams.jsonl`).

## Unknowns this leaves

- Still open from the client session: which ordering channels are used, the contents of the login and the character
  packet, the mod-list exchange (this server runs no mods), and steady-state traffic with zombies and other players
  (the 60 s hold was a lone player in a house).
- **Client authority over state is not measured** (the roadmap's last clause). It needs a client in the world and a
  scenario that moves, hits and loots while the server logs what it accepts; do it after a capture works.
- Whether the server's unsolicited 0x86 frames come from game logic or a transport extension is not decided.
- Whether the library is exactly 4.081 is not decided (protocol byte 6 only says the 3.x/4.x protocol).
- Rate and size under load, behaviour with several clients, and the Steam transport (relay, query port, auth) are
  not covered; this server runs without Steam.

## Risks

- The default route needs gamescope and the NVIDIA driver; the software fallback needs a hand-extracted LLVM here
  (fragile across package updates) and is too slow for a full session.
- The new-character flow is driven by clicking fixed screen positions; a changed layout stalls it (the run then
  times out and the screenshots show where).
- The client mod walks UI screens by calling their handlers. Another game build can rename them; the mod prints
  its state so a stall is visible.
- Terms-of-service state is per profile; the flag is only written when `--accept-tos` is passed (owner-approved for
  scratch profiles on 2026-11-03).
- Audio silencing depends on the client being denied the sound server; the runner checks and kills, but a leak of
  about a quarter second is possible before the check sees a stream.
- A proxy in the path adds latency and one extra source port, which the server sees as the client; the server
  never sees the client's real address (fine on loopback).
