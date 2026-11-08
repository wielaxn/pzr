#!/usr/bin/env python3
"""Exact comparison of the engine's map dump with the oracle's golden map_dump (harness map_files).

    python3 tools/parity/map_files/compare.py [--golden RUN_DIR|FILE] [--engine FILE] [--show N] [--json OUT]
    python3 tools/parity/map_files/compare.py --self-test

Both files are JSON lines. Compared kinds and keys: "cell" by (x, y), "building" and "room" by id, "chunk" by
(wx, wy), "square" by (x, y, z); every field listed in FIELDS must be equal (lists in order). The meta line's
lot_directories and sizes must be equal. The golden is recorded with an empty basement placement file (spec B9),
so nothing is deferred. Exit status 0: no difference.
Python 3.11+, standard library only.
"""
import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN_DIR = ROOT / ".local" / "golden" / "map_dump"
FIELDS = {
    "cell": ("rooms", "buildings", "intensity"),
    "building": ("x", "y", "x2", "y2", "min_level", "max_level", "basement", "rooms", "emptyoutside"),
    "room": ("name", "level", "rects", "x", "y", "x2", "y2", "area", "emptyoutside", "building", "objects"),
    "chunk": ("why", "loaded", "min_level", "max_level", "empty_squares"),
    "square": ("room", "objects"),
}
META_FIELDS = ("lot_directories", "cell_squares", "chunk_squares", "cell_chunks")


def key_of(row):
    k = row["kind"]
    if k == "cell":
        return (row["x"], row["y"])
    if k in ("building", "room"):
        return row["id"]
    if k == "chunk":
        return (row["wx"], row["wy"])
    return (row["x"], row["y"], row["z"])


def newest_valid_run(base):
    for d in sorted((p for p in Path(base).glob("2*") if p.is_dir()), reverse=True):
        try:
            if json.loads((d / "meta.json").read_text()).get("valid"):
                return d / "snapshots.jsonl"
        except (OSError, ValueError):
            continue
    raise SystemExit(f"no valid golden run under {base}")


def load(path):
    """({kind: {key: row}}, meta row or None); raises ValueError on a repeated key."""
    path = Path(path)
    if path.is_dir():
        path = path / "snapshots.jsonl"
    out, meta = {k: {} for k in FIELDS}, None
    for n, text in enumerate(path.read_text().splitlines(), 1):
        if not text.strip():
            continue
        row = json.loads(text)
        kind = row.get("kind")
        if kind == "meta":
            meta = row
        if kind not in FIELDS:
            continue
        key = key_of(row)
        if key in out[kind]:
            raise ValueError(f"{path}:{n}: {kind} {key!r} repeats")
        out[kind][key] = row
    return out, meta


def compare(golden, engine, ignore=None):
    """{kind: {'missing': [...], 'extra': [...], 'different': [(key, field)]}}; engine keys in ignore are skipped."""
    ignore = ignore or {}
    diff = {}
    for kind, fields in FIELDS.items():
        g, e = golden[kind], engine[kind]
        d = {"missing": sorted(set(g) - set(e), key=str),
             "extra": sorted(set(e) - set(g) - set(ignore.get(kind, ())), key=str), "different": []}
        for key in sorted(set(g) & set(e), key=str):
            for f in fields:
                if g[key].get(f) != e[key].get(f):
                    d["different"].append((key, f))
        diff[kind] = d
    return diff


def meta_differences(gmeta, emeta):
    if gmeta is None or emeta is None:
        return ["meta line missing"]
    return [f for f in META_FIELDS if gmeta.get(f) != emeta.get(f)]


def report(diff, golden, engine, show):
    for kind, d in diff.items():
        print(f"{kind}: golden {len(golden[kind])} compared, engine {len(engine[kind])}")
        for what in ("missing", "extra"):
            if d[what]:
                print(f"  {what}: {len(d[what])}, first {d[what][:show]}")
        by_field = {}
        for key, f in d["different"]:
            by_field.setdefault(f, []).append(key)
        for f, keys in sorted(by_field.items()):
            print(f"  {f}: {len(keys)} differ")
            for key in keys[:show]:
                print(f"    {key}: golden {json.dumps(golden[kind][key].get(f))[:400]}")
                print(f"    {' ' * len(str(key))}  engine {json.dumps(engine[kind][key].get(f))[:400]}")


def any_difference(diff):
    return any(d[w] for d in diff.values() for w in ("missing", "extra", "different"))


def self_test():
    path = newest_valid_run(GOLDEN_DIR)
    golden, meta = load(path)
    assert all(golden[k] for k in FIELDS), "every kind of line is present"
    assert any(b["basement"] for b in golden["building"].values()), "the map's own basements are listed"
    assert not any_difference(compare(golden, golden)), "golden vs itself must pass"
    engine = json.loads(json.dumps({k: list(d.values()) for k, d in golden.items()}))
    engine = {k: {key_of(r): r for r in rows} for k, rows in engine.items()}
    sq = sorted(engine["square"], key=str)[0]
    engine["square"][sq]["objects"] = engine["square"][sq]["objects"][::-1] + [{"s": "zz", "t": "IsoObject"}]
    b = sorted(engine["building"], key=str)[0]
    engine["building"][b]["x2"] += 1
    gone = sorted(engine["room"], key=str)[0]
    del engine["room"][gone]
    engine["cell"][(9999, 9999)] = {"kind": "cell", "x": 9999, "y": 9999}
    diff = compare(golden, engine)
    assert diff["square"]["different"] == [(sq, "objects")], diff["square"]
    assert diff["building"]["different"] == [(b, "x2")], diff["building"]
    assert diff["room"]["missing"] == [gone] and diff["cell"]["extra"] == [(9999, 9999)], diff
    assert not meta_differences(meta, meta) and meta_differences(meta, None)
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "engine.jsonl"
        p.write_text(json.dumps({"kind": "cell", "x": 1, "y": 2}) + "\n" + json.dumps({"kind": "other"}) + "\n")
        assert set(load(p)[0]["cell"]) == {(1, 2)}
    print(f"self-test OK on {path.parent.name}: identical passes; object order, an extra object, a changed bound, a"
          f" missing room, an extra cell and a missing meta line are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", type=Path, default=None)
    ap.add_argument("--engine", type=Path, default=engine_out(ROOT) / "map_dump.jsonl")
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--json", type=Path, default=None, help="write the differences as JSON")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    golden_all, gmeta = load(args.golden or newest_valid_run(GOLDEN_DIR))
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    engine, emeta = load(args.engine)
    golden = golden_all
    diff = compare(golden, engine)
    report(diff, golden, engine, args.show)
    bad_meta = meta_differences(gmeta, emeta)
    if bad_meta:
        print(f"meta: differs in {bad_meta}")
    if args.json:
        args.json.write_text(json.dumps({k: {w: [str(x) for x in v] for w, v in d.items()} for k, d in diff.items()},
                                        indent=1))
    ok = not any_difference(diff) and not bad_meta
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
