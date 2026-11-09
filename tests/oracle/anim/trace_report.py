#!/usr/bin/env python3
"""Reads the animation trace of tests/oracle/anim/trace_locomotion.lua (spec/render/animation-state.md, animation-clips.md).

    python3 tests/oracle/anim/trace_report.py .local/motion/anim_loco-RUNID

Per phase tag (idle, walk, walk_stop, run, ...): the animation state and action state seen, each track that appeared (name, layer), the update and the
wall time at which its weight first exceeded 0.01 and first reached 0.99, the same for its fall to below 0.01, the frame time between updates, and the
largest deferred movement per update. This gives the blend-in and blend-out times the nodes really have (compare with m_BlendTime of the node files)
and the order in which nodes switch.
"""
import collections
import json
import sys
from pathlib import Path


def main(folder):
    rows = [json.loads(l) for l in (Path(folder) / "mod_output.jsonl").read_text().splitlines() if l.strip()]
    anim = [r for r in rows if r.get("kind") == "anim"]
    print(f"{len(anim)} anim rows")
    by = collections.OrderedDict()
    for r in anim:
        by.setdefault((r["who"], r["tag"]), []).append(r)
    for (who, tag), rs in by.items():
        ms = [b["ms"] - a["ms"] for a, b in zip(rs, rs[1:])]
        dt = sorted(ms)[len(ms) // 2] / 1000 if ms else 0
        print(f"== {who} {tag}: {len(rs)} updates, median update {dt * 1000:.1f} ms; action {sorted({r.get('act') for r in rs if r.get('act')})} anim {sorted({r.get('an') for r in rs if r.get('an')})}")
        tracks = collections.OrderedDict()
        for i, r in enumerate(rs):
            for layer, ti, name, t, w in r.get("tr", []):
                e = tracks.setdefault((layer, name), {"first": None, "full": None, "last": None, "gone": None, "wmax": 0})
                if w and w > 0.01 and e["first"] is None:
                    e["first"] = i
                if w and w >= 0.99 and e["full"] is None:
                    e["full"] = i
                if w and w > 0.01:
                    e["last"] = i
                e["wmax"] = max(e["wmax"], w or 0)
        for (layer, name), e in tracks.items():
            rise = (e["full"] - e["first"]) * dt if e["full"] is not None and e["first"] is not None else None
            print(f"   layer {layer} {name:28s} appears at update {e['first']} full at {e['full']} (rise {rise if rise is None else round(rise, 3)} s) last above 0.01 at {e['last']} max {e['wmax']:.3f}")
        dm = [abs(x) for r in rs for x in (r.get("dm") or [0, 0])]
        if dm:
            print(f"   largest deferred movement per update {max(dm):.4f}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
