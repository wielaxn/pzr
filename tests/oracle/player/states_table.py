#!/usr/bin/env python3
"""Dump the player's action group (states, flags, transitions with their conditions) from the user's install as one text table.

    python3 tests/oracle/player/states_table.py [--install .local/oracle-install] > .local/golden/player/states_table.txt

Reads only media/actiongroups/player (class A data). The output is game data and stays under .local/.
Standard library only. Resolves x_include of the default transition files; x_extends is not used in this group.
"""
import argparse
import os
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def cond_text(c):
    parts = []
    for ch in c:
        t = ch.tag
        if t in ("isTrue", "isFalse"):
            parts.append(("" if t == "isTrue" else "!") + (ch.text or "").strip())
        elif t in ("eventOccurred", "eventNotOccurred"):
            parts.append(("event:" if t == "eventOccurred" else "!event:") + (ch.text or "").strip())
        elif t == "compare":
            parts.append("%s%s%s" % (ch.get("a"), ch.get("op"), ch.get("b")))
        elif t in ("lessEqual", "less", "gtr", "gtrEqual", "notEquals"):
            parts.append("%s %s %s" % (ch.get("a"), t, ch.get("b")))
        else:
            parts.append("%s:%s" % (t, (ch.text or "").strip()))
    return " & ".join(parts)


def read_transitions(path, group):
    out = []
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError as e:
        return [("?parse", str(e), "", {})]
    inc = root.get("x_include")
    if inc:
        out += read_transitions((path.parent / inc).resolve(), group)
    nodes = [root] if root.tag == "transition" else list(root.findall("transition"))
    for n in nodes:
        tgt = n.findtext("transitionTo") or ""
        conds = []
        for c in n.findall("conditions"):
            conds.append(cond_text(c))
        attrs = {k: (n.findtext(k) or "") for k in ("conditionPriority", "asSubstate", "transitionOut")}
        out.append((tgt, " | ".join(conds), "", attrs))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--install", default=".local/oracle-install")
    ap.add_argument("--group", default="player")
    a = ap.parse_args()
    g = Path(a.install) / "media" / "actiongroups" / a.group
    print("initial:", ET.parse(g / "actionGroup.xml").getroot().findtext("initial"))
    default = g / "defaultTransitions.xml"
    for d in sorted(p for p in g.iterdir() if p.is_dir()):
        flags, tags = [], []
        trans = []
        for f in sorted(d.iterdir(), key=lambda p: p.name.lower()):
            if f.suffix.lower() != ".xml":
                continue
            root = ET.parse(f).getroot()
            if root.tag == "ActionState":
                for k in ("isSubState", "isSometimesSubState", "isGrapplerState"):
                    if root.findtext(k) == "true":
                        flags.append(k)
                tags += [t.text for t in root.findall("tag")]
                for v in root.findall("variables/var"):
                    flags.append("var:" + (v.get("key") or ""))
            elif root.tag in ("tags", "childTags"):
                tags += [t.text for t in root.iter("tag")]
            else:
                trans += read_transitions(f, a.group)
        print("STATE %s %s tags=%s" % (d.name, " ".join(flags), ",".join(x for x in tags if x)))
        for t in sorted(trans, key=lambda t: int(t[3].get("conditionPriority") or 0)):
            ex = " ".join("%s=%s" % (k, v) for k, v in t[3].items() if v)
            print("   -> %s [%s] %s" % (t[0], t[1], ex))


main()
