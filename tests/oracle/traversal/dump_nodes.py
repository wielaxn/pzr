#!/usr/bin/env python3
"""Prints the animation nodes of the player's traversal states from the install (class A data): for each state folder the node name, clip, looped,
blend time, blend-out time, speed scale, deferred-motion fields, conditions, events and the entries to other nodes.

    python3 tests/oracle/traversal/dump_nodes.py [--state climbfence ...] [--json OUT]

Spec: spec/sim/player-traversal.md, "The animation sets". Standard library; the install is read through `.local/config.toml`
(tests/oracle/anim/anim_nodes.py resolves x_extends and x_include).
"""
import argparse
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "anim"))
import anim_nodes as an  # noqa: E402

STATES = ["climbfence", "climbwindow", "climbwall", "climbrope", "climbdownrope", "climbladder", "climbladderdown",
          "falling", "falldown", "knockeddown", "getup", "onground", "collide", "bumped"]
FIELDS = ["m_Looped", "m_SpeedScale", "m_BlendTime", "m_BlendOutTime", "m_DeferredBoneName", "m_deferredBoneAxis",
          "m_useDeferedRotation", "m_maxTorsoTwist", "m_EarlyTransitionOut", "m_SyncTrackingEnabled", "m_Priority", "m_ConditionPriority"]


def events(element):
    out = []
    for ev in element.findall("m_Events"):
        when = an.text(ev, "m_Time") or ("%s%%" % int(float(an.text(ev, "m_TimePc")) * 100) if an.text(ev, "m_TimePc") else "?")
        out.append({"event": an.text(ev, "m_EventName"), "at": when, "param": an.text(ev, "m_ParameterValue") or ""})
    return out


def dump(states):
    base = Path(an.pzmodel_read.install_media()) / "AnimSets" / "player"
    rows = []
    for path in sorted(base.rglob("*.xml")):
        state = path.relative_to(base).parts[0].lower()
        if state not in states:
            continue
        el = an.parse_resolved(path)
        if el.tag != "animNode":
            continue
        node = an.Node(state, el, path.stem)
        if node.abstract:
            continue
        rows.append({
            "state": state, "file": path.stem, "name": node.name, "clip": node.clip, "blends": node.blend_clips,
            "fields": {f: an.text(el, f) for f in FIELDS if an.text(el, f) is not None},
            "conditions": [c.row() for c in node.conditions],
            "events": events(el),
            "entries": [{"to": e.target or "-", "in": e.blend_in, "out": e.blend_out, "clip": e.clip} for e in node.entries],
        })
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--state", action="append")
    ap.add_argument("--json")
    a = ap.parse_args()
    rows = dump([s.lower() for s in (a.state or STATES)])
    if a.json:
        Path(a.json).write_text(json.dumps(rows, indent=1))
    for r in rows:
        f = " ".join(f"{k[2:]}={v}" for k, v in r["fields"].items())
        print(f"{r['state']}/{r['file']}  node={r['name']}  clip={r['clip'] or r['blends']}  {f}")
        if r["conditions"]:
            print("    when " + " & ".join(f"{n}{'' if t in ('BOOL','STRING') else ' '+t}={v}" for n, t, v in r["conditions"]))
        for e in r["events"]:
            print(f"    event {e['event']} @{e['at']} {e['param']}")
        for e in r["entries"]:
            print(f"    entry -> {e['to']} in={e['in']} out={e['out']}" + (f" clip={e['clip']}" if e['clip'] else ""))


if __name__ == "__main__":
    main()
