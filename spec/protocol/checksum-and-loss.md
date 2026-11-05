# Login checksums and packet-loss behaviour

Ledger ids: protocol.login.checksum.002, net.transport.loss.001          Tier: exact (digests), statistical (timings)
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/protocol/checksum-and-loss.md"

## Behaviour

At login the client proves it has the same game files as the server by sending three digests (packet 0, kind 1, L5.1 of
`login-handshake.md`). This spec defines the three digests exactly (the earlier text said only "32 hex characters"). The
second half describes what the server's transport does when datagrams are lost: how often it sends an unacknowledged
reliable frame again, when it uses negative acknowledgements, and how long a silent client is kept.

## Rules: digests (C)

Each digest is the lowercase hexadecimal MD5 of one byte stream. The stream is the contents of a list of files joined end to
end, with every byte 0x0D (carriage return) removed from each file before it is added. A file's path is its path below the
install's root (`media/...`), and files are listed as follows. All three were reproduced from the install and equal the digests
the stock client sent in capture cap12 (`tests/oracle/protocol/checksum_digest.py`: lua `c5358d4a72a74d028feba3064311ebf5`,
script `c0879551d4dc43fdee81226a2ea6155c`, animation `3193bf160eb7f8a20be1f0a726d06c68`, all three OK).

- **C1 Lua digest.** All `.lua` files under `media/lua/shared`, then all under `media/lua/client`, then all under
  `media/lua/server` (1,395 files in the pinned build: 376, 725, 294), each of the three lists sorted by path, comparing
  characters without regard to case. (Any other combination of the three folders, or one sorted list of all, gives a different
  digest.) Files named `SandboxVars.lua` are left out when they occur (none in the stock tree). Mod Lua files follow the game's
  list in the order the Lua loader uses (source only; not measured).
- **C2 Script digest.** All `.txt` files under `media/scripts` (1,004), ordered by their path written in lower case (the game
  lists scripts under lower-case names): first every file whose own file name starts with `template_`, then all others, each
  group by lower-case path compared as plain text. The bytes come from the real file. Mod script files follow, ordered the same
  way (source only).
- **C3 Animation digest.** All files (xml) under `media/AnimSets` and `media/actiongroups` together (6,231), sorted by path
  without regard to case as one list (sorting the two folders separately gives a different digest). Mod files follow (source only).
- **C4 Group and file digests (source only).** After a wrong total, the exchange continues with kind 2 (digests of groups of up to
  20 files in list order, ten groups per message) and kind 3 (digests of single files), where a group digest is the MD5 of the
  group's files joined as above and a file digest is the MD5 of one file. Not exercised: the stock server accepted the
  totals above, and the bot only tested the failing total (kind 1 answered with three false flags, then the player is removed
  after some seconds, `login-handshake.md` L5).

## Rules: loss (L), measured on loopback with a dropping proxy

Method: one protocol bot in the world, a proxy between it and the server that drops chosen datagrams, all datagrams timed
(`tests/oracle/protocol/loss_run.py`; runs under `.local/golden/ownership/`).

- **L1 The server sends an unacknowledged reliable frame again every 40 ms, with no back-off and no limit while the client is
  alive.** With every client-to-server datagram dropped (so no acknowledgements arrive) the repeats of each reliable index came 0.040 s
  apart (median 0.040, range 0.029 to 0.041) for the 62 repeats counted of every one of the 63 frames; with every
  server-to-client datagram dropped for 30 s the server sent 19,531 datagrams (650 per second), repeated 354 frames up to 744 times
  each, at the same 0.040 s gap, and the bot, which kept sending acknowledgements and pings, stayed connected. (Loopback round trip
  is near zero, so 40 ms may be a floor on the retransmission timer rather than a constant; not measured with delay.)
- **L2 A silent client is dropped after about 10 seconds.** From the moment every client datagram was dropped the player was gone from the
  server's online list 11.0 s later (polled once per second, so between 10.0 and 11.0 s); the bot, hearing the server, did not notice.
  Any datagram from the client, not only acknowledgements, keeps it alive (the deaf run).
- **L3 Negative acknowledgements.** With 20 percent random loss both ways for 30 s the server sent 16 negative acknowledgements (NAK,
  header 0xa0; layout as an acknowledgement, `raknet-transport.md` T1.10) and 106 acknowledgements for the 385 datagrams the client sent;
  the bot's own transport sends none. In the same run 108 server frames were sent more than once (most 10 times, gaps 0.040 s), none
  needed a second timeout step. Every frame was delivered; the player stayed connected.
- **L4 Duplicates** of a reliable frame that arrive again are acknowledged again and delivered once (the bot saw 64 to 7,793 duplicate
  frames in the runs and no game-level effect).

## Quirks

None.

## Ranges and edge cases

Not measured: loss with real network delay, the client-to-server direction of the retransmission timer (the stock client's own
timers), the maximum number of repeats before a disconnect when the client is alive but deaf, congestion control, and the idle timeout
of a client that keeps answering pings but sends nothing else.

## Harness

`python3 tests/oracle/protocol/checksum_digest.py` (digests against a capture); `python3 tests/oracle/protocol/loss_run.py silence|deaf|random`.
