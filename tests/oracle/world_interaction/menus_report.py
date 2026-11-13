#!/usr/bin/env python3
"""World context menu captures (tests/oracle/world_interaction/menus_client.lua): print them as tables and compare two captures.

    python3 tests/oracle/world_interaction/menus_report.py show RUN_DIR [--tag PREFIX]       one row per option, label, translation key, greyed, handler, tooltip
    python3 tests/oracle/world_interaction/menus_report.py compare STOCK_DIR OURS_DIR        per tag: same entries (label, greyed, handler, submenu shape) or the first difference
    python3 tests/oracle/world_interaction/menus_report.py keys RUN_DIR                      the distinct translation keys the run offered, with the tags that offered them

RUN_DIR holds mod_output.jsonl (the motion harness output of a menus run). Labels are the English texts; the translation key is found by looking the text up in the
install's English translation files (read at run time from .local/oracle-install; nothing of the install is copied). Entries the stock puts in every menu
(the walk-to and sit-on-ground rows) are kept: they are part of the contract. Debug rows never appear (the stock client runs without debug).
Exit status of `compare`: 0 when every stock tag is matched, 1 otherwise. Standard library only.
"""
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TRANSLATE = ROOT / ".local" / "oracle-install" / "media" / "lua" / "shared" / "Translate" / "EN"
# the text of a tooltip carries layout markup that is not part of what the menu offers
MARKUP = re.compile(r"<[^>]*>")


def load_keys():
    rev = {}
    for f in glob.glob(str(TRANSLATE / "*.json")):
        try:
            data = json.load(open(f))
        except (OSError, ValueError):
            continue
        if isinstance(data, dict):
            for k, v in data.items():
                if isinstance(v, str):
                    rev.setdefault(v, []).append(k)
    return rev


def load_menus(run_dir):
    menus = {}
    for line in open(Path(run_dir) / "mod_output.jsonl"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("ev") == "menu" and row.get("tag"):
            menus[row["tag"]] = row
    return menus


def flat(rows, depth=0):
    for r in rows or []:
        yield depth, r
        yield from flat(r.get("sub"), depth + 1)


def shape(rows):
    """What a comparison looks at: label, greyed, handler, nested the same way; tooltips by their text without markup."""
    out = []
    for r in rows or []:
        tip = MARKUP.sub("", r.get("tip") or "").strip() if r.get("tip") else None
        out.append((r.get("name"), bool(r.get("na")), r.get("fn"), tip, shape(r.get("sub"))))
    return out


def show(run_dir, prefix):
    keys = load_keys()
    for tag, row in load_menus(run_dir).items():
        if prefix and not tag.startswith(prefix):
            continue
        p = row.get("player", {})
        print(f"## {tag}  outside={p.get('outside')} room={p.get('room')} inv={row.get('inv')}")
        for depth, r in flat(row.get("rows")):
            k = ",".join(keys.get(r.get("name"), [])[:2])
            tip = MARKUP.sub(" ", r.get("tip") or "").strip()
            print(f"{'  ' * (depth + 1)}{r.get('name')!r}{' [grey]' if r.get('na') else ''}  key={k or '-'}  fn={r.get('fn')}{'  tip=' + tip[:80] if tip else ''}")


def compare(stock_dir, ours_dir):
    stock, ours = load_menus(stock_dir), load_menus(ours_dir)
    bad = 0
    for tag, row in stock.items():
        if tag not in ours:
            print(f"MISSING  {tag}")
            bad += 1
            continue
        a, b = shape(row.get("rows")), shape(ours[tag].get("rows"))
        if a == b:
            print(f"same     {tag}")
        else:
            bad += 1
            print(f"DIFFER   {tag}")
            for (x, y) in zip(a, b):
                if x != y:
                    print(f"   stock {x[:4]}\n   ours  {y[:4]}")
                    break
            else:
                print(f"   stock has {len(a)} entries, ours {len(b)}")
    return 0 if bad == 0 else 1


def keys_of(run_dir):
    keys = load_keys()
    seen = {}
    for tag, row in load_menus(run_dir).items():
        for _, r in flat(row.get("rows")):
            seen.setdefault(r.get("name"), set()).add(tag)
    for name in sorted(seen, key=str):
        print(f"{name!r}\t{','.join(keys.get(name, [])[:2]) or '-'}\t{len(seen[name])} tags")


def main(argv):
    if len(argv) >= 3 and argv[1] == "show":
        show(argv[2], argv[4] if len(argv) > 4 and argv[3] == "--tag" else None)
        return 0
    if len(argv) == 4 and argv[1] == "compare":
        return compare(argv[2], argv[3])
    if len(argv) == 3 and argv[1] == "keys":
        keys_of(argv[2])
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
