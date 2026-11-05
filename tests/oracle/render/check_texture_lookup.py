#!/usr/bin/env python3
"""Which sub-texture the client's texture lookup returns when a name is in several packs, and what it returns for texture names that match no file.

    python3 tests/oracle/render/check_texture_lookup.py RUN [--ref .local/golden/texturepacks_ref/reference.jsonl]

RUN is a screens.py run made with `--texture-names FILE` (tools/oracle/screens.py; the client mod writes `kind: "textures"` lines to
`mod_output.jsonl` with the answer of the game's texture lookup for every name of FILE: size, trimmed offsets, frame size and the place in the page
as fractions). The reference file lists every sub-texture of every stock pack (page size, rectangle, offsets, frame size). For each name that is in
more than one pack the script prints which pack's entry the answer equals (by page size and rectangle), and for names that are in none the answer.
Spec: spec/data/texture-packs.md C8 and spec/data/clothing-outfits.md I7 (question data.texturepacks.format.001).
"""
import argparse
import collections
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TOL = 0.0006   # the client mod writes the fractions with four digits


def pow2(n):
    """The client uploads a page padded to a power of two (453 x 447 becomes 512 x 512); the answer's place in the page is relative to that."""
    p = 1
    while p < n:
        p *= 2
    return p


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--jsonl", help="read this file instead of the run's mod_output.jsonl")
    ap.add_argument("--ref", default=str(ROOT / ".local" / "golden" / "texturepacks_ref" / "reference.jsonl"))
    args = ap.parse_args()
    ref = collections.defaultdict(list)
    for line in Path(args.ref).read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "subtexture":
            ref[d["name"]].append(d)
    rows = []
    for line in (Path(args.jsonl) if args.jsonl else ROOT / ".local" / "golden" / "screens" / args.run / "mod_output.jsonl").read_text().splitlines():
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("kind") == "textures":
            rows += d["rows"]
    print(f"{len(rows)} answers")
    by_pack = collections.Counter()
    unmatched = []
    for r in rows:
        cands = ref.get(r["name"], [])
        if len(cands) < 2 or not r.get("found"):
            continue
        hit = []
        for c in cands:
            if r.get("xs") is not None and r.get("xe") is not None and abs(r["xs"] - c["x"] / pow2(c["page_w"])) < TOL \
                    and abs(r["ys"] - c["y"] / pow2(c["page_h"])) < TOL and abs(r["xe"] - (c["x"] + c["w"]) / pow2(c["page_w"])) < TOL \
                    and abs(r["ye"] - (c["y"] + c["h"]) / pow2(c["page_h"])) < TOL:
                hit.append(c["pack"])
        if not hit:
            # fall back to the size and offsets
            hit = [c["pack"] for c in cands if r.get("w") == c["w"] and r.get("h") == c["h"] and r.get("ox") == c["ox"] and r.get("oy") == c["oy"]]
            tag = "size"
        else:
            tag = "rect"
        packs = sorted(c["pack"] for c in cands)
        same_sizes = len({(c["w"], c["h"], c["ox"], c["oy"]) for c in cands}) == 1
        if len(hit) == 1:
            by_pack[(tuple(packs), hit[0], tag)] += 1
        else:
            unmatched.append((r["name"], packs, hit, same_sizes))
    print("duplicated names answered by pack (packs holding the name, pack of the answer, how matched): count")
    for k, v in sorted(by_pack.items(), key=lambda kv: -kv[1]):
        print(f"  {v:4d}  {k[0]} -> {k[1]} ({k[2]})")
    print(f"{len(unmatched)} duplicated names with no single match (identical entries or unmatched)")
    for u in unmatched[:15]:
        print("  ", u)
    print("not found / other names:")
    for r in rows:
        if r["name"] in ref and len(ref[r["name"]]) >= 2:
            continue
        print("  ", r["name"], "found" if r.get("found") else "NOT FOUND", {k: r.get(k) for k in ("w", "h", "wo", "ho", "ox", "oy", "tname")} if r.get("found") else "")


if __name__ == "__main__":
    sys.exit(main())
