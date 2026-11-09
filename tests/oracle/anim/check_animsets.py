#!/usr/bin/env python3
"""Counts over the animation set and action group XML of the install (spec/render/animation-state.md AS1, AS6, AS7, AS9, AS11, AS12, AS13, AS21).

    python3 tests/oracle/anim/check_animsets.py [--json OUT.json]

Counts what the files write, without resolving x_extends (so a node that inherits a value is not counted for it): node files per set, condition types,
the variables named in node conditions and in action transitions, event names with their parameters and sets, blend times, defaults frequencies, ragdoll nodes.
"""
import collections
import glob
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmodel_read as r  # noqa: E402


def main():
    media = r.install_media()
    out = {}
    sets, ctypes, cvars, blend, blendout, events, params, evsets = (collections.Counter() for _ in range(8))
    ragdoll = collections.Counter()
    flags = collections.Counter()
    for p in glob.glob(str(media / "AnimSets" / "*" / "**" / "*.xml"), recursive=True):
        t = open(p, errors="replace").read()
        s = Path(p).relative_to(media / "AnimSets").parts[0]
        sets[s] += 1
        for m in re.finditer(r"<m_Conditions[^>]*>\s*<m_Name>([^<]*)</m_Name>(?:\s*<m_Type>([^<]*)</m_Type>)?", t):
            cvars[m.group(1).lower()] += 1
            ctypes[m.group(2) or "(none)"] += 1
        for m in re.finditer(r"<m_BlendTime>([^<]*)", t):
            blend[m.group(1)] += 1
        for m in re.finditer(r"<m_BlendOutTime>([^<]*)", t):
            blendout[m.group(1)] += 1
        for m in re.finditer(r"<m_Events[^>]*>(.*?)</m_Events>", t, flags=re.S):
            n = re.search(r"<m_EventName>([^<]*)", m.group(1))
            if n:
                events[n.group(1)] += 1
                evsets[(n.group(1), s)] += 1
                pv = re.search(r"<m_ParameterValue>([^<]*)", m.group(1))
                if pv:
                    params[(n.group(1), pv.group(1))] += 1
        for k in ("m_Looped>false", "m_Looped>true", "m_EarlyTransitionOut>true", "m_AnimReverse>true", "m_StopAnimOnExit>true", "m_isRagdoll>true"):
            flags[k] += t.count("<" + k)
        if "<m_isRagdoll>true" in t:
            ragdoll[s] += 1
    avars = collections.Counter()
    for p in glob.glob(str(media / "actiongroups" / "*" / "**" / "*.xml"), recursive=True):
        t = open(p, errors="replace").read()
        for m in re.finditer(r"<(isTrue|isFalse)>([^<]*)", t):
            avars[m.group(2).strip().lower()] += 1
        for m in re.finditer(r'<compare [^>]*a="([^"]*)"', t):
            avars[m.group(1).strip().lower()] += 1
    out = {"node_files_by_set": dict(sets), "condition_types": dict(ctypes), "node_condition_variables": dict(cvars.most_common()),
           "action_condition_variables": dict(avars.most_common()), "event_counts": dict(events.most_common()),
           "event_parameters": {f"{k[0]}={k[1]}": v for k, v in params.most_common()}, "blend_time": dict(blend.most_common()),
           "blend_out_time": dict(blendout.most_common()), "flags": dict(flags), "ragdoll_nodes_by_set": dict(ragdoll)}
    print(f"node files {sum(sets.values())} in {len(sets)} sets; node condition variables {len(cvars)}; action condition variables {len(avars)}; event names {len(events)} ({sum(events.values())} events)")
    print("condition types", dict(ctypes))
    print("top node variables", cvars.most_common(10))
    print("top action variables", avars.most_common(10))
    print("top events", events.most_common(10))
    print("ragdoll nodes", dict(ragdoll), "flags", dict(flags))
    if "--json" in sys.argv:
        dest = Path(sys.argv[sys.argv.index("--json") + 1])
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
