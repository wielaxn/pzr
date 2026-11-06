#!/usr/bin/env python3
"""Write .local/golden/save/item_classes.tsv (full item type -> item kind) from an items_dump_inst golden run.
The kind is the runtime class the stock game makes for the item (Food, Clothing, HandWeapon, ...), which follows the script's
ItemType one to one (spec/save/item-records.md I5). Usage: python3 tools/save/item_kinds.py [snapshots.jsonl]"""
import ast, json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT = ROOT / ".local" / "golden" / "items_dump_inst" / "20261103T095330Z-e9a8b4" / "snapshots.jsonl"
OUT = ROOT / ".local" / "golden" / "save" / "item_classes.tsv"


def main():
    src = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    rows = []
    for line in src.read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") != "item":
            continue
        inst = d.get("inst")
        if isinstance(inst, str):
            try:
                inst = ast.literal_eval(inst)
            except (ValueError, SyntaxError):
                inst = {}
        cls = inst.get("class", "?").split(".")[-1] if isinstance(inst, dict) else "?"
        rows.append((d["full"], cls))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("".join(f"{a}\t{b}\n" for a, b in rows))
    print(f"{len(rows)} items -> {OUT}")


if __name__ == "__main__":
    main()
