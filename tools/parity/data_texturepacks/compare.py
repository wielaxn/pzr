#!/usr/bin/env python3
"""Exact comparison of the engine's texture pack listing with the reference lines (harness data_texturepacks).

    python3 tools/parity/data_texturepacks/compare.py [--reference FILE] [--engine FILE] [--show N]
    python3 tools/parity/data_texturepacks/compare.py --self-test

Lines with "kind" "subtexture" are keyed by (pack, name); every field is compared exactly (README.md).
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
REFERENCE = ROOT / ".local" / "golden" / "texturepacks_ref" / "reference.jsonl"
FIELDS = ("page", "page_w", "page_h", "page_alpha", "x", "y", "w", "h", "ox", "oy", "fw", "fh", "rgba_sha256")


def load(path):
    lines = {}
    for n, text in enumerate(Path(path).read_text().splitlines(), 1):
        if not text.strip():
            continue
        row = json.loads(text)
        if row.get("kind") != "subtexture":
            continue
        key = (row.get("pack"), row.get("name"))
        if not all(isinstance(k, str) for k in key):
            raise ValueError(f"{path}:{n}: subtexture line needs string 'pack' and 'name'")
        if key in lines:
            raise ValueError(f"{path}:{n}: duplicate {key}")
        lines[key] = row
    return lines


def compare(reference, engine):
    diff = {"missing": sorted(set(reference) - set(engine)), "extra": sorted(set(engine) - set(reference)),
            "different": []}
    for key in sorted(set(reference) & set(engine)):
        for field in FIELDS:
            if reference[key].get(field) != engine[key].get(field):
                diff["different"].append((key, field))
    return diff


def self_test():
    ref = {("P", "a"): {"kind": "subtexture", "pack": "P", "name": "a", **{f: 1 for f in FIELDS}},
           ("P", "b"): {"kind": "subtexture", "pack": "P", "name": "b", **{f: 2 for f in FIELDS}}}
    assert not any(compare(ref, ref).values())
    eng = json.loads(json.dumps({"|".join(k): v for k, v in ref.items()}))
    eng = {tuple(k.split("|")): v for k, v in eng.items()}
    eng[("P", "a")]["rgba_sha256"] = "x"
    del eng[("P", "b")]
    eng[("Q", "c")] = {"kind": "subtexture", "pack": "Q", "name": "c"}
    d = compare(ref, eng)
    assert d["different"] == [(("P", "a"), "rgba_sha256")] and d["missing"] == [("P", "b")] and d["extra"] == [("Q", "c")]
    with tempfile.TemporaryDirectory() as t:
        p = Path(t) / "e.jsonl"
        p.write_text(json.dumps(ref[("P", "a")]) + "\n" + json.dumps({"kind": "meta"}) + "\n")
        assert list(load(p)) == [("P", "a")]
    if REFERENCE.exists():
        real = load(REFERENCE)
        assert not any(compare(real, real).values()) and len(real) == 46221, len(real)
    print("self-test OK: identical passes; a changed pixel hash, a missing and an extra line are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--reference", type=Path, default=REFERENCE)
    ap.add_argument("--engine", type=Path, default=engine_out(ROOT) / "texturepacks.jsonl")
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    reference, engine = load(args.reference), load(args.engine)
    diff = compare(reference, engine)
    print(f"reference sub-textures {len(reference)}, engine {len(engine)}")
    for kind in ("missing", "extra"):
        if diff[kind]:
            print(f"  {kind}: {len(diff[kind])}, first {diff[kind][:args.show]}")
    fields = {}
    for key, field in diff["different"]:
        fields.setdefault(field, []).append(key)
    for field, keys in sorted(fields.items()):
        print(f"  {field}: {len(keys)} differ, first {keys[:args.show]}")
    ok = not any(diff.values())
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
