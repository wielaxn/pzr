#!/usr/bin/env python3
"""Round-trip a proxy capture through the wire and packet codecs and report coverage. Standard library only.

  python3 tools/protocol/roundtrip.py .local/captures/cap12 [--json out.json] [--show-errors]

Checks, in order:
  1. every UDP datagram decodes and re-encodes to the same bytes (offline messages, ACK/NAK, data datagrams, frames);
  2. every connection-level message (handshake, pings) decodes and re-encodes to the same bytes;
  3. split packets reassemble; every game packet (0x86) splits into the envelope and a body; each body with a codec
     decodes and re-encodes to the same bytes; coverage is reported per direction and type id as packets, body bytes
     and the share of body bytes the codec decoded (a codec may leave an undecoded tail);
  4. stream checks: the connection-details download (RequestData part data) reassembles to its announced size and
     its leading sections decode; each map chunk download reassembles, matches its announced sizes and inflates as a
     zlib stream to the end.
Exit status 0 when nothing mismatched (undecoded types and tails are reported, not failures).
"""
from __future__ import annotations

import argparse
import collections
import json
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import packets as P  # noqa: E402
import wire as W  # noqa: E402

CHUNK_PIECE_BYTES = 1000
CHUNK_HEADER_BYTES = 17
CHUNK_SAVE_VERSION = 251
DETAILS_REQUEST_ID = 0
PART_DATA = 3


def check_datagrams(rows):
    bad = []
    for r in rows:
        d = bytes.fromhex(r["hex"])
        try:
            x = W.decode_datagram(d)
            ok = W.encode_datagram(x) == d
        except Exception as e:  # noqa: BLE001
            ok = False
            bad.append((r["seq"], repr(e)))
            continue
        if not ok:
            bad.append((r["seq"], "re-encode differs"))
    return bad


def parse_connection_details(stream: bytes):
    """Decode the leading sections of the connection-details download; return (dict, offset reached)."""
    r = P.Reader(stream)
    d = {"is_host": r.flag(), "max_players": r.i32()}
    d["steam_relay"] = r.flag()
    if d["steam_relay"]:
        d["host_steam_id"], d["server_name"] = r.i64(), r.utf()
    d["player_slot"] = r.u8()
    d["role"] = P.read_role(r)
    d["map"] = r.utf()
    d["mods"] = [[r.utf(), r.utf(), r.utf()] for _ in range(r.i32())]
    d["start"] = [r.i32(), r.i32(), r.i32()]
    d["options"] = [[r.utf(), r.utf()] for _ in range(r.i32())]
    return d, r.pos


def write_connection_details(d: dict) -> bytes:
    w = P.Writer()
    w.flag(d["is_host"]); w.i32(d["max_players"]); w.flag(d["steam_relay"])
    if d["steam_relay"]:
        w.i64(d["host_steam_id"]); w.utf(d["server_name"])
    w.u8(d["player_slot"]); P.write_role(w, d["role"]); w.utf(d["map"]); w.i32(len(d["mods"]))
    for m in d["mods"]:
        for s in m:
            w.utf(s)
    for v in d["start"]:
        w.i32(v)
    w.i32(len(d["options"]))
    for k, v in d["options"]:
        w.utf(k); w.utf(v)
    return bytes(w.b)


def run(rows, show_errors=False):
    res = {"datagram_mismatches": check_datagrams(rows)}
    reasm = W.Reassembler()
    internal = collections.Counter()
    internal_bad = []
    cov = collections.OrderedDict()
    errors = []
    parts = collections.defaultdict(dict)   # (what) -> offset -> bytes, plus announced total
    totals = {}
    chunk_requests, chunk_pieces = {}, collections.defaultdict(dict)
    chunk_meta = {}
    t0 = rows[0]["mono"]
    first_seen = {}
    for r in rows:
        d = bytes.fromhex(r["hex"])
        x = W.decode_datagram(d)
        if not isinstance(x, W.DataDatagram):
            continue
        for f in x.frames:
            whole = reasm.push(r["dir"] + "|" + r.get("client", ""), f)
            if whole is None:
                continue
            if whole[0] != W.GAME_PACKET:
                try:
                    m = W.decode_internal(whole)
                    if W.encode_internal(m) != whole:
                        internal_bad.append((r["seq"], whole.hex()))
                    internal[(r["dir"], whole[0])] += 1
                except Exception as e:  # noqa: BLE001
                    internal_bad.append((r["seq"], repr(e)))
                continue
            type_id, body = P.split_envelope(whole)
            key = (r["dir"], type_id)
            c = cov.setdefault(key, {"packets": 0, "body_bytes": 0, "decoded_bytes": 0, "full": 0, "partial": 0,
                                     "error": 0, "none": 0, "mismatch": 0, "reliability": set(), "channel": set(),
                                     "first_s": round(r["mono"] - t0, 3), "min": 10 ** 9, "max": 0})
            first_seen.setdefault(key, c["first_s"])
            c["packets"] += 1
            c["body_bytes"] += len(body)
            c["min"], c["max"] = min(c["min"], len(body)), max(c["max"], len(body))
            c["reliability"].add(f.reliability)
            c["channel"].add(f.order_channel)
            dec, status = P.decode_body(r["dir"], type_id, body)
            c[status] += 1
            if status in ("full", "partial"):
                tail = len(dec.get("_tail", "")) // 2
                if P.encode_body(r["dir"], type_id, dec) != body:
                    c["mismatch"] += 1
                    errors.append((r["seq"], key, "re-encode differs"))
                else:
                    c["decoded_bytes"] += len(body) - tail
            elif status == "error":
                errors.append((r["seq"], key, dec["_error"]))
            if key == ("s2c", 43) and status in ("full", "partial") and dec["type"] == PART_DATA:
                parts[dec["what"]][dec["offset"]] = bytes.fromhex(dec["data"])
                totals[dec["what"]] = dec["total"]
            if key == ("c2s", 41) and status == "full":
                for n, wx, wy, crc in dec["requests"]:
                    chunk_requests[n] = (wx, wy, crc)
            if key == ("s2c", 40) and status == "full":
                chunk_pieces[dec["request"]][dec["piece"]] = dec
    res["internal"] = {f"{k[0]} {k[1]:#04x}": v for k, v in sorted(internal.items())}
    res["internal_mismatches"] = internal_bad
    res["coverage"] = cov
    res["errors"] = errors
    res["streams"] = check_streams(parts, totals, chunk_requests, chunk_pieces)
    return res


def check_streams(parts, totals, chunk_requests, chunk_pieces):
    out = {"downloads": {}, "chunks": {"requested": len(chunk_requests), "received": len(chunk_pieces),
                                       "complete": 0, "inflate_ok": 0, "bad": []}}
    for what, pieces in parts.items():
        data, pos, gaps = bytearray(), 0, 0
        for off in sorted(pieces):
            gaps += off != pos
            data += pieces[off]
            pos = off + len(pieces[off])
        info = {"announced": totals[what], "received": len(data), "gaps": gaps, "complete": len(data) == totals[what]}
        if what == DETAILS_REQUEST_ID and info["complete"]:
            try:
                dd, used = parse_connection_details(bytes(data))
                info.update(decoded_prefix_bytes=used, re_encode_equal=write_connection_details(dd) == bytes(data[:used]),
                            map=dd["map"], max_players=dd["max_players"], option_count=len(dd["options"]),
                            mod_count=len(dd["mods"]), start=dd["start"], role=dd["role"]["name"])
            except Exception as e:  # noqa: BLE001
                info["error"] = repr(e)
        out["downloads"][str(what)] = info
    sizes = []
    for n, pcs in chunk_pieces.items():
        any_ = next(iter(pcs.values()))
        total, count = any_["total"], any_["pieces"]
        ok = (sorted(pcs) == list(range(count)) and count == -(-total // CHUNK_PIECE_BYTES)
              and all(p["offset"] == i * CHUNK_PIECE_BYTES for i, p in sorted(pcs.items()))
              and sum(len(p["data"]) // 2 for p in pcs.values()) == total)
        if not ok:
            out["chunks"]["bad"].append(n)
            continue
        out["chunks"]["complete"] += 1
        blob = b"".join(bytes.fromhex(pcs[i]["data"]) for i in range(count))
        try:
            dz = zlib.decompressobj()
            raw = dz.decompress(blob)
            if dz.eof and not dz.unused_data:
                out["chunks"]["inflate_ok"] += 1
                sizes.append((len(blob), len(raw)))
                # inflated chunk header: i32 0, u8 save version, i32 inflated length, i64 CRC-32 of the bytes after it
                if (len(raw) >= CHUNK_HEADER_BYTES and raw[4] == CHUNK_SAVE_VERSION
                        and int.from_bytes(raw[5:9], "big") == len(raw)
                        and int.from_bytes(raw[9:17], "big") == zlib.crc32(raw[CHUNK_HEADER_BYTES:])):
                    out["chunks"]["header_ok"] = out["chunks"].get("header_ok", 0) + 1
            else:
                out["chunks"]["bad"].append(n)
        except zlib.error:
            out["chunks"]["bad"].append(n)
    if sizes:
        out["chunks"]["compressed_total"] = sum(a for a, _ in sizes)
        out["chunks"]["inflated_total"] = sum(b for _, b in sizes)
        out["chunks"]["inflated_min_max"] = [min(b for _, b in sizes), max(b for _, b in sizes)]
    return out


def report(res):
    cov = res["coverage"]
    print(f"datagram mismatches: {len(res['datagram_mismatches'])}   connection-message mismatches: {len(res['internal_mismatches'])}")
    print("connection messages:", res["internal"])
    print()
    print(f"{'dir':4} {'id':>4} {'first_s':>8} {'pkts':>5} {'bytes':>8} {'decoded':>8} {'full':>5} {'part':>5} {'err':>4} "
          f"{'none':>5} {'mism':>4}  rel/chan")
    tp = tb = td = 0
    full_p = 0
    for (d, i), c in sorted(cov.items(), key=lambda kv: kv[1]["first_s"]):
        print(f"{d:4} {i:>4} {c['first_s']:>8} {c['packets']:>5} {c['body_bytes']:>8} {c['decoded_bytes']:>8} {c['full']:>5} "
              f"{c['partial']:>5} {c['error']:>4} {c['none']:>5} {c['mismatch']:>4}  {sorted(c['reliability'])}/"
              f"{sorted(c['channel'], key=str)}")
        tp += c["packets"]; tb += c["body_bytes"]; td += c["decoded_bytes"]; full_p += c["full"]
    print()
    print(f"game packets {tp}; fully decoded {full_p} ({100 * full_p / tp:.1f}%); body bytes {tb}; decoded bytes {td} "
          f"({100 * td / tb:.1f}%)")
    typed = sum(1 for c in cov.values() if c["full"] + c["partial"])
    print(f"(direction, type) pairs seen {len(cov)}; with a codec that decoded something {typed}")
    print(json.dumps(res["streams"], indent=1))
    for e in res["errors"][:20]:
        print("error:", e)


EXPECT_FIELDS = ("packets", "full", "partial", "error", "none")


def coverage_counts(res) -> dict:
    """Per (direction, type id) packet counts of a run: the target a codec implementation has to reach on the same capture."""
    return {f"{d} {i}": {k: c[k] for k in EXPECT_FIELDS} for (d, i), c in sorted(res["coverage"].items(), key=lambda kv: (kv[0][1], kv[0][0]))}


def check_expected(res, expected: dict) -> list:
    """Compare a run with a stored expectation file: a type must decode at least as many packets completely, and a
    partial decode may not turn into an error or a miss. Returns the list of differences (empty = target reached)."""
    got = coverage_counts(res)
    problems = []
    for key, want in expected["types"].items():
        have = got.get(key)
        if have is None:
            problems.append(f"{key}: not in the capture (expected {want['packets']} packets)")
            continue
        if have["packets"] != want["packets"]:
            problems.append(f"{key}: {have['packets']} packets, expected {want['packets']}")
        if have["full"] < want["full"]:
            problems.append(f"{key}: {have['full']} fully decoded, expected at least {want['full']}")
        if have["full"] + have["partial"] < want["full"] + want["partial"]:
            problems.append(f"{key}: {have['full'] + have['partial']} decoded, expected at least {want['full'] + want['partial']}")
    return problems


def jsonable(o):
    if isinstance(o, dict):
        return {(f"{k[0]}:{k[1]}" if isinstance(k, tuple) else k): jsonable(v) for k, v in o.items()}
    if isinstance(o, (set, frozenset)):
        return sorted(o, key=str)
    if isinstance(o, (list, tuple)):
        return [jsonable(v) for v in o]
    return o


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("capture_dir")
    ap.add_argument("--json")
    ap.add_argument("--show-errors", action="store_true")
    ap.add_argument("--expect", metavar="FILE", help="expected per-type counts (tools/protocol/expected/*.json); exit 1 if not reached")
    ap.add_argument("--write-expect", metavar="FILE", help="write the per-type counts of this run as an expectation file")
    ap.add_argument("--codecs", choices=("all", "first"), default="all",
                    help="all: every codec (default); first: only the first-set codecs the Rust crate implements (harness protocol_codec)")
    a = ap.parse_args()
    if a.codecs == "first":
        P.CODECS.clear()
        P.CODECS.update(P.FIRST_SET_CODECS)
    rows = W.load_capture(a.capture_dir)
    res = run(rows, a.show_errors)
    report(res)
    if a.json:
        Path(a.json).write_text(json.dumps(jsonable(res), indent=1) + "\n")
    if a.write_expect:
        Path(a.write_expect).write_text(json.dumps({"capture": Path(a.capture_dir).name, "types": coverage_counts(res)}, indent=1) + "\n")
    missed = []
    if a.expect:
        missed = check_expected(res, json.loads(Path(a.expect).read_text()))
        print(f"expectation {a.expect}: {'reached' if not missed else str(len(missed)) + ' differences'}")
        for m in missed:
            print("  expected:", m)
    bad = len(missed) + (len(res["datagram_mismatches"]) + len(res["internal_mismatches"])
           + sum(c["mismatch"] for c in res["coverage"].values()))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
