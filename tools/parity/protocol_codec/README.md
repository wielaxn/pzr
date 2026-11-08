# Harness protocol_codec

Exact-tier harness for the Rust protocol codec `pz-protocol` (ledger rows `net.transport.*`, `net.envelope.001`,
`net.ids.001`, `net.fields.001`, `net.login.*`, `net.chunk.stream.001`, `net.packet.*`; specs `spec/protocol/`).

## Why there is no oracle run

The wire format was specified from packet captures of the real client and server (class B, `.local/captures/cap12`:
a stock client session, 3,727 datagrams; `.local/captures/probe-login`: a scripted client, 1,886 datagrams). Replaying
them is the check: the codec must decode every datagram, connection message and game packet the capture holds and
encode it back to the same bytes. The Python reference tools `tools/protocol/{wire,packets,roundtrip}.py` were
written from the same specs and give the second, independent set of numbers.

```
reference: python3 tools/protocol/roundtrip.py .local/captures/cap12 --json .local/golden/protocol_codec/cap12.python.json
engine:    cargo run -p pz-protocol --release --example protocol_probe -- .local/captures/cap12 --json .local/engine/protocol_codec/cap12.rust.json
compare:   python3 tools/parity/protocol_codec/compare.py [--show N]
check:     python3 tools/parity/protocol_codec/compare.py --self-test
runner:    python3 tools/parity.py run protocol_codec
```

(The same two commands run for `probe-login`; the runner does all four.)

## What is compared

Per capture, `<name>.python.json` and `<name>.rust.json` (the probe writes the shape of `roundtrip.py --json`):

- the number of datagrams and connection messages that did not re-encode to the same bytes (both 0);
- the connection message counts by direction and id byte;
- per (direction, type id): packets, body bytes, bytes inside decoded fields, full / prefix / error / no-codec counts,
  mismatches, delivery types and channels seen (compared as sets), first-seen second, smallest and largest body;
- the decode errors by datagram and type (the texts differ between the tools and are not compared);
- the stream checks: each data set announced and received, gaps, completeness; the connection-details sections
  (map, player limit, mods, options, start, role) and their exact re-encode; map chunks requested, received,
  reassembled, inflated as zlib streams to the end, with the 17-byte header checks and the compressed and inflated sizes.

On top of that the spec's own headline numbers for cap12 are enforced in `compare.py` (`SPEC_HEADLINES`), taken from
`spec/protocol/packets-first-set.md` "Coverage over cap12": 4,222 game packets of 80 (direction, type) pairs, 2,909
fully decoded, 488 with a decoded prefix, 825 envelope only; 596 of 596 chunks inflate; the connection details are 133,350
bytes. A drift in both tools together is therefore still caught.

## Known weaknesses

- The Python tools and the Rust crate were both written from the same spec text, so a misreading of the spec shared by
  both is not found here; the captures are the authority and every layout was checked against them.
- Packet types never seen in a capture (235 of 303) have no codec and are kept as raw bytes. NAK, resends and
  loss handling are not in any capture.
- Robustness (truncated and garbage input, no panic, decode then encode is byte-identical) is tested by the unit tests
  of `crates/libs/protocol` (`cargo test -p pz-protocol`), not by this harness.

## Second-set codecs (Rust added 2026-11-05)

The Python tool also decodes the second set of packet types (`tools/protocol/packets_second.py`, spec
`spec/protocol/packets-second-set.md`: zombies, combat, item transactions, chat, vehicles, weather and small packets),
and the Rust crate has the same 42 (direction, type) codecs, so both probes run with every codec. The headline numbers
for cap12 in `compare.py` are the second-set ones: 4,222 packets of 80 pairs, 3,004 fully decoded, 776 with a decoded
prefix, 442 envelope only. The per-type targets for cap12 and the twelve bot captures are `tools/protocol/expected/*.json`;
the Rust probe checks them with `protocol_probe CAPTURE --expect tools/protocol/expected/<capture>.json`
(the Python tool does the same with `roundtrip.py ... --expect`). The bot captures are not part of this harness run;
compare their Python and Rust reports by hand with `compare.py`'s functions when a codec changes.
