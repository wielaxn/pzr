# Transport: RakNet protocol 6 over one UDP port

Ledger ids: protocol.transport.offline.001, protocol.transport.frames.001, protocol.transport.reliability.001
Tier: exact (byte layouts, re-encoded byte for byte)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Track C. Written from captures only (class B) and public RakNet documentation (class C); no decompiled source was
needed for this file. Evidence: capture `cap12` (stock client, 4,222 game packets, `.local/captures/cap12/`, copy in
`.local/protocol/session1/`), capture `probe-login` (scripted client, 8 connections, `.local/captures/probe-login/`),
the earlier probes `probe-direct`, `probe1`, `hs1` (note: `docs/plans/spikes/protocol-capture.md`). Checker:
`python3 tools/protocol/roundtrip.py .local/captures/cap12` decodes every UDP datagram with `tools/protocol/wire.py`
and re-encodes it: **3,727 of 3,727 datagrams (cap12) and 1,886 of 1,886 (probe-login) re-encode to the same bytes, 0
differences**; every connection-level message (handshake, pings) also re-encodes exactly. Provenance entry:
`spec/PROVENANCE.md`, "spec/protocol/".

Public layouts this file follows (the layouts were confirmed against the captures; the stock library is a
3.x/4.x-lineage RakNet that speaks protocol byte 6; "exactly 4.081" is not established):
[minecraft.wiki RakNet](https://minecraft.wiki/w/RakNet), [wiki.bedrock.dev RakNet](https://wiki.bedrock.dev/servers/raknet),
[MFDGaming documentation](https://github.com/MFDGaming/MinecraftRakNetDocumentation),
[wiki.vg Raknet_Protocol](https://wiki.vg/Raknet_Protocol). These describe the Bedrock dialect; the differences found
are listed under "Differences from the Bedrock dialect".

## Behaviour

The server listens on one UDP socket (default 16261; no other UDP port without Steam, no TCP). A client opens a
connection with two offline messages, then a three-message connected handshake. After that both sides exchange
datagrams made of frames. A frame carries one message (a connection-level message with first byte below 0x86, or a
game packet whose first byte is 0x86, see [game-packet-envelope](game-packet-envelope.md)). Frames carry a reliability
type; reliable frames are acknowledged and numbered, ordered frames carry an ordering index per channel, messages longer
than about 1,432 bytes are split into numbered pieces. There is no transport encryption and no cookie: a client that
sends only what is written here is accepted (`tools/protocol/login_probe.py`, 8 connections, all accepted).

## Conventions

All integers are listed with their size and byte order. "LE24" is a 24-bit little-endian integer, "BE" is big endian.
Datagram numbers, reliable indices, sequence indices and ordering indices are LE24 and start at 0 for each direction of a
connection. Times are u64 BE milliseconds on the sender's own clock (arbitrary origin); the stock client and server
count from process start, the scripted client counts from its start.

## Rules

### Datagram classes (first byte)

| T1 | First byte | Class | Length (observed) |
|---|---|---|---|
| T1.1 | 0x01, 0x02 | unconnected ping / ping to open connections (offline): time u64 BE, magic, client GUID u64 BE | 33 |
| T1.2 | 0x05 | open connection request 1 (offline) | 1,464 in cap12 (zero padded) |
| T1.3 | 0x06 | open connection reply 1 | 28 |
| T1.4 | 0x07 | open connection request 2 | 34 |
| T1.5 | 0x08 | open connection reply 2 | 35 |
| T1.6 | 0x19 | incompatible protocol version | 26 |
| T1.7 | 0x1c | unconnected pong: echoed ping time u64 BE, server GUID u64 BE, magic; no server-info string after it | 33 |
| T1.8 | 0x80 to 0x8f, bit 0x40 clear, bit 0x20 clear | data datagram | 7 to 1,464 |
| T1.9 | 0xc0 | acknowledgement (ACK) | 7 and more |
| T1.10 | 0xa0 | negative acknowledgement (NAK) | not seen in 5,000+ datagrams; layout as ACK |

A datagram whose first byte is none of these is ignored by the server (garbage and wrong-magic datagrams get no reply,
probe note). The 16 bytes `00 ff ff 00 fe fe fe fe fd fd fd fd 12 34 56 78` ("magic") follow the id byte of every
offline message.

### Offline handshake (cap12, probe-login; all values as seen)

| T2 | Message | Layout after the id byte |
|---|---|---|
| T2.1 | request 1 (0x05), client to server | magic (16), protocol version u8 = **6**, zero padding. The padding makes the whole UDP payload `MTU - 28` bytes long: 1,464 bytes announces MTU 1,492 |
| T2.2 | reply 1 (0x06) | magic (16), server GUID u64 BE, security flag u8 = 0, MTU u16 BE (echoes the request: 1,492) |
| T2.3 | request 2 (0x07) | magic (16), server address (7 bytes, T3.1), MTU u16 BE (1,492), client GUID u64 BE |
| T2.4 | reply 2 (0x08) | magic (16), server GUID u64 BE, client address as the server sees it (7 bytes), MTU u16 BE (1,492), security flag u8 = 0 |
| T2.5 | incompatible protocol (0x19), server to client | protocol version the server accepts u8 = 6, magic (16), server GUID u64 BE (26 bytes; probe note: any request-1 version byte other than 6, from 0 to 12 tested, gets this) |

GUIDs are 64-bit values chosen by each side at start (the stock values seen were about 1.79e15, a millisecond clock
value; any 64-bit value worked for the scripted client). The server answers every offline step in the same millisecond.
The stock client sent one request 1 only (no MTU stepping) and the server accepted 1,492. With a 1,372-byte request 1
the earlier probe got MTU 1,400 back, so the reply is `request length + 28`, no clamping seen below 1,492.

### Addresses (T3)

| T3 | Layout |
|---|---|
| T3.1 | 7 bytes: version u8 = 4, four address bytes each **inverted** (`255 - byte`), port u16 BE. Seen: 127.0.0.1 is `04 80 ff ff fe`. Only version 4 occurs |

### Connected handshake (frames inside data datagrams)

| T4 | Message | Frame reliability | Layout (the first byte is the message id) |
|---|---|---|---|
| T4.1 | connection request (0x09), client to server | reliable (2) | client GUID u64 BE, client time u64 BE, security u8 = 0 (18 bytes) |
| T4.2 | connection accepted (0x10), server to client | reliable ordered (3), channel 0 | client address (7), system index u16 BE = 0, ten internal addresses (7 each; the server lists its own interface addresses and repeats the last ones), time of the request u64 BE (the value from T4.1), server time u64 BE. 96 bytes |
| T4.3 | new incoming connection (0x13), client to server | reliable ordered, channel 0 | server address (7), ten internal addresses (7 each; the stock client lists its local interface addresses; the scripted client sent ten copies of 127.0.0.1:0 and was accepted), server time u64 BE (echo of T4.2's second time), client time u64 BE. 94 bytes |
| T4.4 | connected ping (0x00), both directions | unreliable (0) | time u64 BE (9 bytes) |
| T4.5 | connected pong (0x03), both directions | unreliable (0) | time of the ping u64 BE, own time u64 BE (17 bytes) |
| T4.6 | disconnect notification (0x15), server to client | seen after a denied login (reliability not decoded) | no body |

Order seen: request 1, reply 1, request 2, reply 2, then datagram 0 with T4.1, ACK, T4.2, ACK, T4.3. The whole
handshake took 21 ms on loopback. A client may send game packets in the same millisecond as T4.3 (the stock client sent
its login packet at +10 ms; the scripted client in the same instant).

Keep-alive: right after T4.3 each side sends two pings 11 ms apart (client times 30 and 41 ms), then one about every 5 s
(25 from the client and 24 from the server in cap12 over 103 s), each answered by a pong in the same millisecond.

### Data datagram (T5)

| T5 | Offset | Size | Field |
|---|---|---|---|
| T5.1 | 0 | 1 | flags: bit 0x80 always set; bit 0x40 clear (else ACK); bit 0x20 clear (else NAK); bit 0x04 always set in every stock datagram; bit 0x08 set on datagrams sent while more data waits in the sender's queue (RakNet "continuous send": 699 of 2,123 server data datagrams, 16 of 507 client data datagrams). Values seen: 0x84 and 0x8c. The receiver does not care: the scripted client sent only 0x84 and was accepted |
| T5.2 | 1 | 3 | datagram number, LE24; +1 per data datagram, from 0, no gaps and no repeats in either direction in cap12 (0 to 2,122 from the server, 0 to 506 from the client; in the public docs a resend gets a new number) |
| T5.3 | 4 | rest | frames, back to back until the end of the datagram |

Up to 28 frames share a datagram (server to client); a datagram is never padded.

### Frame (T6)

| T6 | Field | Size | Meaning |
|---|---|---|---|
| T6.1 | flags | 1 | bits 7 to 5: reliability type (T7); bit 4: split flag; bits 3 to 0: zero in every frame seen |
| T6.2 | length | 2 | payload length **in bits**, u16 BE (always a multiple of 8 here); payload bytes = length / 8 |
| T6.3 | reliable index | 3 | LE24; present for reliability 2, 3, 4 (and 6, 7) |
| T6.4 | sequence index | 3 | LE24; present for reliability 1 and 4 (not seen) |
| T6.5 | ordering index | 3 | LE24; present for reliability 1, 3, 4, 7; followed by T6.6 |
| T6.6 | ordering channel | 1 | u8; seen 0, 1, 4, 5, 9, 10, 11, 12, 13, 14 |
| T6.7 | split count | 4 | u32 BE; only when the split flag is set: the number of pieces |
| T6.8 | split id | 2 | u16 BE; only when split; same for every piece of one message; 72 ids (0 to 71) were used in cap12, counting up, no reuse |
| T6.9 | split index | 4 | u32 BE; only when split; 0-based position of this piece |
| T6.10 | payload | length / 8 | the message (one piece when split) |

Order of the optional fields as listed. Frame header sizes seen: 3 (unreliable), 6 (reliable), 10 (reliable
ordered), plus 10 more when split. A split piece repeats the reliable index (each piece gets its own new reliable index),
the ordering index (the **same** one in every piece of a message, 37 messages on channel 10 show 74 frames with 37
indices) and the ordering channel.

### Reliability types (T7)

| T7 | Value | Name | Seen | Behaviour measured |
|---|---|---|---|---|
| T7.1 | 0 | unreliable | yes (pings, zombie and animal position streams) | no index; no ACK-driven resend |
| T7.2 | 1 | unreliable sequenced | no | layout from the public docs only (source only: used by the unreliable player update, packet type 14) |
| T7.3 | 2 | reliable | yes | reliable index; acknowledged; no ordering guarantee |
| T7.4 | 3 | reliable ordered | yes | reliable index plus ordering index and channel; delivered in order per channel |
| T7.5 | 4 | reliable sequenced | no | public docs only |
| T7.6 | 5 to 7 | the same with delivery receipts | no | sent without the receipt flag on the wire; do not appear |

Which type and channel each game packet type uses: [packet-ids.tsv](packet-ids.tsv) (observed against annotated; all 67
types seen in cap12 match, with one exception, T7.8). **T7.7**: an unreliable packet that does not fit one datagram
travels as a reliable split message (type 62 in cap12: 237 packets, 210 unreliable, 27 reliable split messages).
**T7.8**: server-sent global-object packets (type 144) use reliable ordered on channel 0, client-sent ones use plain reliable
(no channel); the TSV gives the type's default and a sender may use another one.

### Splitting (T8)

| T8 | Rule | Evidence |
|---|---|---|
| T8.1 | A message is split when its payload is larger than one datagram holds. Pieces are 1,432 bytes of payload each, the last piece holds the rest. Same size for reliable and reliable ordered pieces | 72 split messages, 189 pieces, every non-final piece 1,432 bytes at MTU 1,492 |
| T8.2 | Largest unsplit payload seen 1,298 bytes; smallest split message 1,799 bytes. Between them the threshold is not pinned (1,432 is consistent) | cap12 |
| T8.3 | Largest message: 16,778 bytes (12 pieces). Receivers must reassemble pieces that arrive in any order and in different datagrams (reliable pieces arrive out of order only if a datagram is lost; none was) | cap12 |
| T8.4 | A datagram holding a 1,432-byte piece is 1,452 bytes (reliable) or 1,456 bytes (ordered) long; the largest datagram seen was 1,457 bytes (server) and 1,464 bytes (client, the padded request 1) | cap12 |
| T8.5 | Client datagrams are small: median 10 bytes (ACKs), 97% under 500 bytes; the client sent no split message in cap12 (client game packets top out at 807 bytes, the padded request 1 aside) | cap12 |

### Acknowledgements (T9)

| T9 | Offset | Size | Field |
|---|---|---|---|
| T9.1 | 0 | 1 | 0xc0 (ACK) or 0xa0 (NAK) |
| T9.2 | 1 | 2 | record count, u16 BE |
| T9.3 | 3 | per record | flag u8 (1 = single, 0 = range), first number LE24, and for a range the last number LE24 (inclusive). The numbers are **datagram numbers** (T5.2), not reliable indices |

| T9 | Rule | Evidence |
|---|---|---|
| T9.4 | Every data datagram is acknowledged exactly once; 628 client ACK datagrams and 465 server ACK datagrams covered 2,122 of the 2,123 server and all 507 client data datagrams (the last server datagram arrived as the capture ended) | cap12 |
| T9.5 | ACKs are delayed about **10 ms**: median 10.2 ms, 95th percentile 15.7 ms, maximum 20.2 ms from receipt (measured at the proxy); datagrams received in that window share one ACK datagram, as one range or several records. 400 single and 228 range records from the client, 426 and 39 from the server | cap12 |
| T9.6 | A scripted client that ACKs each datagram at once (one single record each) is accepted | probe-login |
| T9.7 | No NAK, no resend of a reliable frame and no repeated reliable index in 103 s of loopback traffic: loss handling (resend timing, NAK use) is **not observed** | cap12 |

### Sizes and rates for sizing a transport (T10)

Server to client in cap12: 2,590 datagrams, 1,534,674 bytes in 103.8 s; the peak was 150 to 440 KB per 10 s while the
world loaded. Client to server: 1,137 datagrams, 62,212 bytes. 1,919 of 3,727 datagrams were at most 100 bytes.

## Ranges and edge cases

- Numbers wrap at 2^24 in the public docs; no wrap was reached (largest datagram number 2,122, largest reliable index 3,598).
- The ordering channel is a u8 on the wire; packet types use channels 0 to 14 (game envelope doc).
- Unknown: how a server treats a reliable index it has seen before, a missing datagram number, an ordering gap, a split
  piece count of 0 or above 12, a payload length beyond the datagram, or a flags byte outside T5.1. Reject and drop is
  the safe choice; nothing was observed.
- Unknown: the idle timeout (no traffic for how long drops a connection), the client's way to close (the stock client
  was killed with the process; the server sends 0x15 to a denied client, T4.6).

## Differences from the Bedrock dialect (for implementers who start from those docs)

- Request 1 carries protocol byte 6, not 11 or 10; reply 1 has no cookie and "security" is 0.
- The unconnected pong (0x1c) is exactly 33 bytes: time, GUID, magic, no advertised server string. Server lists
  cannot read server data from it.
- The 0x10 and 0x13 messages carry **ten** internal addresses, version-4 only; there are no 20-address variants.
- The magic is the same 16 bytes.
- No encryption and no checksum on the datagram.

## Randomness

None. GUIDs are arbitrary 64-bit values.

## Lua-visible API

None at this layer. The Lua call that starts a connection (`serverConnect`, from the capture spike) is listed in
[login-handshake](login-handshake.md).

## Harness

`tools/protocol/roundtrip.py` (datagram and frame re-encode, connection-message re-encode, split reassembly);
`tools/protocol/login_probe.py` (an independent client built from this file). Both run with the standard library only.
Parity harness registration for a Rust codec is part of step 7.1 (the Rust `pz-protocol` crate decodes
`datagrams.jsonl` and must pass the same checks).

## Not specified (open)

Resend timers, NAK generation, congestion and bandwidth limits, connection timeout, multiple clients on one server
(probe-login ran eight in sequence, never at the same time under load), the Steam transport. Questions are in
`spec/QUESTIONS.md` (protocol.transport.*).
