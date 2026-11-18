#!/usr/bin/env python3
"""Exact comparison of the Rust protocol probe's report with the Python reference tool's report (harness
protocol_codec).

    python3 tools/parity/protocol_codec/compare.py [--reference-dir DIR] [--engine-dir DIR] [--show N]
    python3 tools/parity/protocol_codec/compare.py --self-test

For each capture in scenario.toml [compare] captures, <name>.python.json (tools/protocol/roundtrip.py --json) and
<name>.rust.json (protocol_probe --json) must agree on every re-encode mismatch count, the connection message
counts, the per-(direction, type) coverage (packets, bytes, decoded bytes, full/partial/error/none counts, delivery
types and channels, first seen second, smallest and largest body) and the stream checks (downloads, chunk
reassembly, zlib inflate, header checks). The specs' own headline numbers for cap12 are checked as well, so a drift
in both tools together is still caught. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
REFERENCE_DIR = ROOT / ".local" / "golden" / "protocol_codec"
ENGINE_DIR = ROOT / ".local" / "engine" / "protocol_codec"

# spec/protocol/packets-second-set.md "Coverage" (cap12 with all codecs; the first set alone gave 2,909 full, 488 partial,
# 825 envelope only), raknet-transport.md header, game-packet-envelope.md. 2026-11-17: the multiplayer codecs
# (tools/protocol/mp_codecs, Rust messages animals, climate, iso_region, map_objects, radio) took 446 packets from envelope
# only to full (3,004 + 446 = 3,450; the climate packet is full, so partial 776 - 4 = 772; envelope only 442 - 442 = 0). The spec's
# own Coverage figures are older (question in spec/QUESTIONS.md).
SPEC_HEADLINES = {
    "cap12": {"packets": 4222, "full": 3450, "partial": 772, "envelope_only": 0, "pairs": 80,
              "chunks_complete": 596, "chunks_inflate_ok": 596, "download_0_bytes": 133350},
}


def scenario():
    return tomllib.loads((Path(__file__).with_name("scenario.toml")).read_text())


def as_set(values):
    return sorted(json.dumps(v) for v in values)


def coverage_difference(key, python, rust):
    out = []
    for field in sorted(set(python) | set(rust)):
        a, b = python.get(field), rust.get(field)
        if field in ("reliability", "channel"):
            a, b = as_set(a), as_set(b)
        if a != b:
            out.append(f"{key} {field}: python {a} rust {b}")
    return out


def compare_reports(python, rust):
    """Differences between the two reports as a list of readable lines (empty: identical)."""
    out = []
    for field in ("datagram_mismatches", "internal_mismatches"):
        if len(python[field]) != len(rust[field]):
            out.append(f"{field}: python {len(python[field])} rust {len(rust[field])}")
    if python["internal"] != rust["internal"]:
        out.append(f"connection messages: python {python['internal']} rust {rust['internal']}")
    for key in sorted(set(python["coverage"]) ^ set(rust["coverage"])):
        side = "python" if key in python["coverage"] else "rust"
        out.append(f"coverage {key}: only in {side}")
    for key in sorted(set(python["coverage"]) & set(rust["coverage"])):
        out += coverage_difference(key, python["coverage"][key], rust["coverage"][key])
    errors = [sorted((e[0], e[1]) for e in report["errors"]) for report in (python, rust)]
    if errors[0] != errors[1]:
        out.append(f"decode errors differ: python {errors[0][:5]} rust {errors[1][:5]}")
    out += stream_differences(python["streams"], rust["streams"])
    return out


def stream_differences(python, rust):
    py, rs = json.loads(json.dumps(python)), json.loads(json.dumps(rust))
    for streams in (py, rs):
        streams["chunks"]["bad"] = sorted(streams["chunks"]["bad"])
    return [f"streams.{part}: python {py[part]} rust {rs[part]}" for part in ("downloads", "chunks")
            if py[part] != rs[part]]


def headline_differences(name, report):
    expected = SPEC_HEADLINES.get(name)
    if not expected:
        return []
    cov = report["coverage"].values()
    actual = {
        "packets": sum(c["packets"] for c in cov),
        "full": sum(c["full"] for c in cov),
        "partial": sum(c["partial"] for c in cov),
        "envelope_only": sum(c["none"] + c["error"] for c in cov),
        "pairs": len(report["coverage"]),
        "chunks_complete": report["streams"]["chunks"]["complete"],
        "chunks_inflate_ok": report["streams"]["chunks"]["inflate_ok"],
        "download_0_bytes": report["streams"]["downloads"]["0"]["received"],
    }
    out = [f"{name} headline {k}: spec {v} got {actual[k]}" for k, v in expected.items() if actual[k] != v]
    mismatches = (len(report["datagram_mismatches"]) + len(report["internal_mismatches"])
                  + sum(c["mismatch"] for c in cov))
    return out + ([f"{name}: {mismatches} re-encode mismatches"] if mismatches else [])


def run(reference_dir, engine_dir, show):
    failures = 0
    for name in scenario()["compare"]["captures"]:
        paths = (reference_dir / f"{name}.python.json", engine_dir / f"{name}.rust.json")
        missing = [p for p in paths if not p.exists()]
        if missing:
            print(f"{name}: missing {missing[0]} (run the probes first)")
            failures += 1
            continue
        python, rust = (json.loads(p.read_text()) for p in paths)
        diffs = compare_reports(python, rust) + headline_differences(name, rust)
        packets = sum(c["packets"] for c in rust["coverage"].values())
        print(f"{name}: {len(rust['coverage'])} (direction, type) pairs, {packets} game packets, "
              f"{len(diffs)} difference(s)")
        for line in diffs[:show]:
            print("  " + line)
        failures += bool(diffs)
    print("PASS" if not failures else "FAIL")
    return 1 if failures else 0


def sample_report():
    cov = {"c2s:1": {"packets": 2, "body_bytes": 10, "decoded_bytes": 10, "full": 2, "partial": 0, "error": 0,
                     "none": 0, "mismatch": 0, "reliability": [3], "channel": [0], "first_s": 0.5, "min": 5, "max": 5}}
    return {"datagram_mismatches": [], "internal_mismatches": [], "internal": {"c2s 0x09": 1}, "coverage": cov,
            "errors": [], "streams": {"downloads": {"0": {"announced": 3, "received": 3, "gaps": 0, "complete": True}},
                                      "chunks": {"requested": 1, "received": 1, "complete": 1, "inflate_ok": 1,
                                                 "bad": []}}}


def self_test():
    base = sample_report()
    assert not compare_reports(base, json.loads(json.dumps(base)))
    other = json.loads(json.dumps(base))
    other["coverage"]["c2s:1"]["full"] = 1
    other["coverage"]["c2s:1"]["channel"] = [None]
    assert len(compare_reports(base, other)) == 2
    other = json.loads(json.dumps(base))
    other["coverage"]["s2c:5"] = other["coverage"]["c2s:1"]
    other["streams"]["chunks"]["inflate_ok"] = 0
    other["datagram_mismatches"] = [[7, "re-encode differs"]]
    assert len(compare_reports(base, other)) == 3
    reordered = json.loads(json.dumps(base))
    reordered["coverage"]["c2s:1"]["reliability"] = [3, 2]
    base["coverage"]["c2s:1"]["reliability"] = [2, 3]
    assert not compare_reports(base, reordered), "delivery types compare as sets"
    assert headline_differences("cap12", sample_report()), "cap12 headline numbers must be enforced"
    assert not headline_differences("probe-login", sample_report())
    print("self-test OK: identical reports pass; a changed count, a changed channel, a missing type, a stream "
          "difference and a datagram mismatch are found; delivery type lists compare as sets")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--reference-dir", type=Path, default=REFERENCE_DIR)
    ap.add_argument("--engine-dir", type=Path, default=ENGINE_DIR)
    ap.add_argument("--show", type=int, default=10)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    return self_test() if args.self_test else run(args.reference_dir, args.engine_dir, args.show)


if __name__ == "__main__":
    sys.exit(main())
