#!/usr/bin/env python3
"""The nodes of the player's `actions` animation set (spec/sim/action-animations.md AA-D1 to AA-D8): one row per node with the `PerformingAction` value it answers,
its other conditions, clip, speed scale, loop flag, blend time, the upper-body mask (bones and weights, or "default"), and the animation events it fires (name, time, parameter).

    python3 tests/oracle/anim/action_nodes_table.py                 # summary counts to stdout, the table to .local/reports/action-nodes.tsv
    python3 tests/oracle/anim/action_nodes_table.py --action eat    # the rows of one PerformingAction value (case-insensitive)
    python3 tests/oracle/anim/action_nodes_table.py --events        # every event name with count and the nodes that fire it

Own code, standard library only; the install is read through .local/config.toml (anim_nodes.py). Nothing here is game material: the table stays under .local/.
"""
import argparse
import collections
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import anim_nodes as A  # noqa: E402

DEFAULT_MASK = "default(Spine1 0.5, Neck 1, BackPack 1, Prop1 1, Prop2 1)"      # animation-state AS18


def mask_of(element):
    bones = []
    for w in element.findall("m_SubStateBoneWeights"):
        name = A.text(w, "boneName") or "?"
        weight = A.text(w, "weight") or "1"
        desc = (A.text(w, "includeDescendants") or "true").lower() == "true"
        bones.append(f"{name.replace('Bip01_', '')} {float(weight):g}{'' if desc else ' only'}")
    return "; ".join(bones) if bones else DEFAULT_MASK


def events_of(element):
    out = []
    for e in element.findall("m_Events"):
        name = A.text(e, "m_EventName") or "?"
        time = A.text(e, "m_Time") or A.text(e, "m_TimePc") or "?"
        param = A.text(e, "m_ParameterValue") or ""
        out.append(f"{name}@{time}" + (f"={param}" if param else ""))
    return out


def rows():
    base = A.pzmodel_read.install_media() / "AnimSets" / "player" / "actions"
    for path in sorted(base.glob("*.xml")):
        el = A.parse_resolved(path)
        if el.tag != "animNode":
            continue
        conds = [A.Condition(c) for c in el.findall("m_Conditions")]
        action = [c.value for c in conds if c.name == "performingaction"]
        other = [f"{c.name}{'!=' if c.type == 'STRNEQ' else '='}{c.value}" for c in conds if c.name != "performingaction"]
        yield {"file": path.stem, "name": A.text(el, "m_Name"), "action": "|".join(action), "other": ", ".join(other),
               "clip": A.text(el, "m_AnimName") or "", "speed": A.text(el, "m_SpeedScale") or "", "looped": A.text(el, "m_Looped") or "",
               "blend": A.text(el, "m_BlendTime") or "", "mask": mask_of(el), "events": events_of(el),
               "alternates": [A.text(a, "m_AnimName") for a in el.findall("m_AlternateAnims")]}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--action")
    ap.add_argument("--events", action="store_true")
    args = ap.parse_args()
    table = list(rows())
    if args.events:
        by = collections.defaultdict(list)
        for r in table:
            for e in r["events"]:
                by[e.split("@")[0]].append(r["name"])
        for name, nodes in sorted(by.items(), key=lambda kv: -len(kv[1])):
            print(f"{name}\t{len(nodes)}\t{', '.join(sorted(set(nodes))[:12])}")
        return 0
    if args.action:
        for r in table:
            if r["action"].lower() == args.action.lower():
                print(r)
        return 0
    out = ROOT / ".local" / "reports" / "action-nodes.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w") as fh:
        fh.write("file\tname\tperformingAction\tother conditions\tclip\tspeed\tlooped\tblend\tmask\tevents\n")
        for r in table:
            fh.write("\t".join([r["file"], r["name"] or "", r["action"], r["other"], r["clip"], r["speed"], r["looped"], r["blend"], r["mask"], "; ".join(r["events"])]) + "\n")
    actions = collections.Counter(r["action"] for r in table)
    print(f"{len(table)} nodes, {len(actions)} PerformingAction values, {sum(1 for r in table if r['mask'] == DEFAULT_MASK)} with the default mask, "
          f"{sum(1 for r in table if r['events'])} with events; table in {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
