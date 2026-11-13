#!/usr/bin/env python3
"""Writes spec/protocol/packet-capabilities.tsv: for each of the 303 game packet ids, the capability a connection needs to send it and who handles it.

Spec-writer tool: it reads the decompiled game (class E, ../pzr-reference/pz/current) and writes only numbers and capability names (the names also
exist as rows of the `capabilities` table of every server database, so they are observable data). Run:

    python3 tools/protocol/gen_packet_capabilities.py [--check]

Columns: id, label (from packet-ids.tsv), capability, handling (a bit set from the declaration: 1 server handles it, 2 client handles it, 4 the client handles it while loading; 0 none),
handled_by_table (S/C/L letters of packet-ids.tsv), agrees (yes/no). --check also verifies that every capability name occurs among the rows of the
admin role of the kept persistence sample (.local/golden/multiplayer/persistence/cache-sample/db). Standard library only.
"""
import re
import sqlite3
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT.parent / "pzr-reference" / "pz" / "out" / "zombie" / "network"
OUT = ROOT / "spec" / "protocol" / "packet-capabilities.tsv"
IDS = ROOT / "spec" / "protocol" / "packet-ids.tsv"


def enum_entries():
    text = (SRC / "PacketTypes.java").read_text()
    body = text[text.index("public enum PacketType"):]
    body = body[body.index("{") + 1:]
    end = body.index(";\n", body.index("SyncEntityResource("))
    body = body[:end]
    entries, depth, cur = [], 0, ""
    for ch in body:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        if ch == "," and depth == 0:
            entries.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        entries.append(cur.strip())
    return entries


def class_file(name):
    hits = list((SRC / "packets").rglob(name + ".java")) or list(SRC.parent.rglob(name + ".java"))
    return hits[0] if hits else None


def describe(entry):
    m = re.match(r"(\w+)\((.*)\)\s*$", entry, re.S)
    name, args = m.group(1), m.group(2).strip()
    cm = re.match(r"(\w+)\.class$", args)
    if cm:
        f = class_file(cm.group(1))
        s = f.read_text() if f else ""
        a = re.search(r"@PacketSetting\(([^)]*)\)", s)
        if not a:
            return name, "?", "?"
        cap = re.search(r"requiredCapability\s*=\s*Capability\.(\w+)", a.group(1))
        ht = re.search(r"handlingType\s*=\s*(\d+)", a.group(1))
        return name, cap.group(1) if cap else "?", ht.group(1) if ht else "?"
    cap = re.search(r"Capability\.(\w+)", args)
    rest = args[cap.end():] if cap else ""
    parts = [p.strip() for p in rest.lstrip(",").split(",")]
    parts = (parts + ["null", "null", "null"])[:3]
    handling = (1 if parts[0] != "null" else 0) | (2 if parts[1] != "null" else 0) | (4 if parts[2] != "null" else 0)
    return name, cap.group(1) if cap else "?", str(handling)


def main():
    entries = enum_entries()
    ids = [ln.split("\t") for ln in IDS.read_text().splitlines()[1:]]
    rows = []
    for i, e in enumerate(entries):
        _, cap, ht = describe(e)
        label = ids[i][1] if i < len(ids) else "?"
        table = ids[i][2] if i < len(ids) else "?"
        bits = int(ht) if ht.isdigit() else -1
        want = ("S" if bits & 1 else "") + ("C" if bits & 2 else "") + ("L" if bits & 4 else "")
        agrees = "yes" if bits >= 0 and (set(want) == set(table) or (bits == 0 and table in ("-", ""))) else "no"
        rows.append((i, label, cap, ht, table, agrees))
    OUT.write_text("id\tlabel\tcapability\thandling\thandled_by_table\tagrees\n" + "".join("\t".join(map(str, r)) + "\n" for r in rows))
    print(len(rows), "rows;", sum(1 for r in rows if r[5] == "no"), "disagree with the handled_by column of packet-ids.tsv")
    if "--check" in sys.argv:
        db = ROOT / ".local/golden/multiplayer/persistence/cache-sample/db"
        c = sqlite3.connect(next(db.glob("*.db")))
        names = {r[0] for r in c.execute("select name from capabilities where role=7")}
        missing = sorted({r[2] for r in rows} - names - {"?"})
        print("capabilities not among the admin role rows:", missing)


if __name__ == "__main__":
    main()
