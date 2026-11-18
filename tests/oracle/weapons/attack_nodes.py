#!/usr/bin/env python3
"""The attack nodes of the player's animation set (spec/sim/weapon-melee.md WM-A and spec/sim/weapon-firearms.md WF-A): one row per node of the
state folders `melee`, `ranged`, `shove`, `shoveAim`, `shoveWithFirearm`, `shoveWithHandgun`, `stomp`, `aim`, `aim-strafe`: the conditions
(variable and value), the clip, the speed scale variable or number, the blend times, the loop flag, and the events (name, time, parameter).

    python3 tests/oracle/weapons/attack_nodes.py [STATE ...]          # default: all the states above
    python3 tests/oracle/weapons/attack_nodes.py --events             # for each event name: count, parameters, the times seen
    python3 tests/oracle/weapons/attack_nodes.py --lengths            # the length in seconds (speed 1) of every clip the rows name

Own code, standard library only; reads the install through .local/config.toml (the helpers of tests/oracle/anim). Nothing printed here is
game material to commit.
"""
import collections
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tests" / "oracle" / "anim"))
sys.path.insert(0, str(HERE.parents[2] / "tools" / "oracle"))
import anim_nodes as A  # noqa: E402

STATES = ["melee", "ranged", "shove", "shoveaim", "shovewithfirearm", "shovewithhandgun", "stomp", "aim", "aim-strafe", "aim-sneak"]


def events_of(element):
    out = []
    for e in element.findall("m_Events"):
        name = A.text(e, "m_EventName") or "?"
        time = A.text(e, "m_Time") or A.text(e, "m_TimePc") or "?"
        out.append((name, time, A.text(e, "m_ParameterValue") or ""))
    return out


def rows(states):
    base = A.pzmodel_read.install_media() / "AnimSets" / "player"
    for path in sorted(base.rglob("*.xml")):
        state = path.parent.name.lower()
        if path.parent.parent.name.lower() in states:
            state = path.parent.parent.name.lower()
        if state not in states and path.parent.name.lower() not in states:
            continue
        el = A.parse_resolved(path)
        if el.tag != "animNode":
            continue
        conds = [A.Condition(c) for c in el.findall("m_Conditions")]
        yield {
            "state": state, "group": path.parent.name, "file": path.stem,
            "conditions": ", ".join(f"{c.name}{'!=' if c.type == 'STRNEQ' else '='}{c.value}" for c in conds),
            "clip": A.text(el, "m_AnimName") or "", "speed": A.text(el, "m_SpeedScale") or "",
            "blend": A.text(el, "m_BlendTime") or "", "blend_out": A.text(el, "m_BlendOutTime") or "",
            "looped": A.text(el, "m_Looped") or "", "events": events_of(el),
        }


def clip_seconds(name):
    """The length of a clip in seconds at speed 1: its last key tick over the file's ticks per second (None when the file is not found)."""
    base = A.pzmodel_read.install_media() / "anims_X" / "Bob"
    for path in base.iterdir():
        if path.stem.lower() == name.lower() and path.suffix.lower() == ".x":
            data = A.pzmodel_read.read_x(path)
            ticks = data.get("ticks_per_second") or 4800
            last = max((a["last_tick"] for a in data["animation_sets"]), default=0)
            return last / ticks
    return None


def main(argv):
    if "--lengths" in argv:
        seen = {}
        for r in rows(STATES):
            if r["clip"] and r["clip"] not in seen:
                seen[r["clip"]] = clip_seconds(r["clip"])
        for name, sec in sorted(seen.items()):
            print(f"{name}\t{'' if sec is None else f'{sec:.3f}'}")
        return 0
    if "--events" in argv:
        seen = collections.defaultdict(lambda: [0, set(), set()])
        for r in rows(STATES):
            for name, time, param in r["events"]:
                seen[name][0] += 1
                seen[name][1].add(param)
                seen[name][2].add(time)
        for name, (count, params, times) in sorted(seen.items(), key=lambda kv: -kv[1][0]):
            print(f"{name}: {count}; parameters {sorted(params)[:8]}; times {sorted(times)[:10]}")
        return 0
    states = [a.lower() for a in argv if not a.startswith("-")] or STATES
    for r in rows(states):
        ev = "; ".join(f"{n}@{t}" + (f"={p}" if p else "") for n, t, p in r["events"])
        print("\t".join([r["group"], r["file"], r["conditions"], r["clip"], r["speed"], r["blend"], r["blend_out"], r["looped"], ev]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
