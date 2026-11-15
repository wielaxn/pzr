#!/usr/bin/env python3
"""Compares the observations of the S1 item probes (tests/oracle/items/s1_*.lua) from two runs: the stock server (golden) and ours.

    python3 tests/oracle/items/check_s1.py                       # golden against the newest other valid stock run (is the probe deterministic?)
    python3 tests/oracle/items/check_s1.py --ours FILE.jsonl     # golden against the lines our host wrote for the same probes
    python3 tests/oracle/items/check_s1.py --golden DIR --ours FILE --show 40
    python3 tests/oracle/items/check_s1.py --probe s2_actions --ours FILE.jsonl    # the S2 probes (action times and effects)
    python3 tests/oracle/items/check_s1.py --ours FILE.jsonl --rows new.,rand.,hook.,weight.set    # only the rows whose tag starts with one of these
    python3 tests/oracle/items/check_s1.py --probe s1_accept --ours FILE.jsonl     # which items a container takes (s1_accept.lua; ours: item_probe --file s1_accept.lua), 58 rows
    python3 tests/oracle/items/check_s1.py --probe s1_oncreate --ours FILE.jsonl    # the draws of the 367 creation hooks (s1_item_oncreate.lua): rows `hook.draw`, tested by shares, see check_oncreate.py

The probes are joined in order and run with the sim runner, one JSON line per observation (`tag` names it). The same files must run on our
host with a `ctx` that offers `player()`, `emit(table)` and `tick(n)` (tools/oracle_mod/media/lua/server/PzrSim.lua is the model).
Lines are matched by position and tag. Differences that are not behaviour are normalised away: player ids and object addresses in event
texts, float noise below 1e-5, and the observations of random draws, which are compared by their shape (the tags in RANDOM_TAGS: only the key
set and the types of the values must agree; the distinct counts must be at least the stock's half, so a constant where the stock draws is caught).
Exit status 0 when nothing differs.
"""
import argparse
import glob
import json
import os
import re
import sys

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
GOLDEN = os.path.join(REPO, ".local", "golden", "sim", "s1_items")

# Tags whose values come from random draws: compared by shape, and the distinct counts by "at least half of the stock's".
RANDOM_TAGS = ("rand.", "new.ids", "snap.fluidpick", "snap.keys", "snap.padlockrange", "snap.tint", "snap.moddata", "hooks.sample")
# Keys that hold a distinct count in the random tags.
COUNT_KEYS = ("textures", "tints", "keyids", "names", "ids", "channels", "hammer", "tshirt")
# Items whose creation hook draws a title: their name keys are random.
DRAWN_NAME_ITEMS = ("Base.Newspaper", "Base.Magazine", "Base.WaterBottle")
# s1_snapshot: the keys of a "snap" row that depend on a creation draw (a hook's names and mod data, the fluid picked at random) and are not compared
# for an item whose script has a creation hook or a random fluid.
SNAPSHOT_DRAWN_KEYS = ("keyid", "name", "display", "moddata", "fluid", "weight", "scriptweight", "unequipped", "equipped", "pages", "tooltip", "usesf", "uses", "maxuses")
# Tags that depend on the machine or the clock of the run and are not compared.
SKIP_TAGS = ("transfer.loaded",)


def newest(exclude=None):
    runs = sorted(d for d in glob.glob(os.path.join(GOLDEN, "2026*")) if os.path.isfile(os.path.join(d, "out.jsonl")))
    if exclude:
        runs = [r for r in runs if os.path.abspath(r) != os.path.abspath(exclude)]
    return runs[-1] if runs else None


def lines(path):
    out = []
    for raw in open(path):
        try:
            d = json.loads(raw)
        except ValueError:
            continue
        if d.get("kind") in ("ready", "start", "end", "error", "progress"):
            continue
        if "tag" in d:
            out.append(d)
    return out


def fluid_is_drawn(fluid):
    """A snapshot `fluid` value `amount/capacity/name/random` is drawn when the script picks the fluid at random or the amount is not the capacity."""
    parts = str(fluid).split("/")
    return len(parts) == 4 and (parts[3] == "true" or parts[0] != parts[1])


def by_item(rows):
    """The `snap` rows first, in the order of the item names (the stock lists its scripts in an order of its own), then the other rows as they came."""
    return sorted(rows, key=lambda r: (0, r.get("item", "")) if r.get("tag") == "snap" else (1, ""))


def restrict(rows, prefixes):
    """The rows whose tag starts with one of the comma-separated prefixes (name `section_error` too to see the sections that did not run)."""
    wanted = tuple(p for p in prefixes.split(",") if p)
    return [r for r in rows if r.get("tag", "").startswith(wanted)]


def normalise(value):
    if isinstance(value, str):
        value = re.sub(r"ID:\d+", "ID:N", value)
        value = re.sub(r"@[0-9a-f]{4,}", "@X", value)
        return value
    return value


def same(a, b):
    a, b = normalise(a), normalise(b)
    if isinstance(a, (int, float)) and isinstance(b, (int, float)) and not isinstance(a, bool) and not isinstance(b, bool):
        return abs(a - b) <= 1e-5 * max(1.0, abs(a), abs(b))
    return a == b


def compare(gold, ours):
    problems = []
    if len(gold) != len(ours):
        problems.append(f"line count: golden {len(gold)}, ours {len(ours)}")
    for i, (g, o) in enumerate(zip(gold, ours)):
        tag = g.get("tag", "")
        if tag != o.get("tag", ""):
            problems.append(f"#{i}: tag {tag!r} against {o.get('tag')!r}")
            continue
        if tag in SKIP_TAGS:
            continue
        if tag.startswith(RANDOM_TAGS):
            if set(g) != set(o):
                problems.append(f"#{i} {tag}: keys differ {sorted(set(g) ^ set(o))}")
            for k in COUNT_KEYS:
                if k in g and isinstance(g[k], (int, float)) and k in o and o[k] * 2 < g[k]:
                    problems.append(f"#{i} {tag}: {k} golden {g[k]} ours {o[k]} (a constant where the stock draws?)")
            continue
        drawn = tag == "snap" and (
            g.get("hook") != "nil" or fluid_is_drawn(g.get("fluid", "")) or g.get("keyid", "-1") != "-1" or g.get("item") in DRAWN_NAME_ITEMS
        )
        for k in sorted(set(g) | set(o)):
            if k in ("name", "display") and g.get("item") in DRAWN_NAME_ITEMS:
                continue
            if drawn and k in SNAPSHOT_DRAWN_KEYS:
                continue
            if tag in ("char", "speed") and k in ("speed", "before"):
                continue  # the server's smoothed game speed before the probe sets it: a property of the run
            if k not in g or k not in o:
                problems.append(f"#{i} {tag}: key {k!r} only in {'golden' if k in g else 'ours'}")
            elif not same(g[k], o[k]):
                problems.append(f"#{i} {tag}: {k}: golden {normalise(g[k])!r} ours {normalise(o[k])!r}")
    return problems


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", help="folder of a valid stock run (default: the newest)")
    ap.add_argument("--ours", help="JSON lines from our host; default: the newest other stock run (a determinism check of the probes)")
    ap.add_argument("--probe", default="s1_items", help="folder name under .local/golden/sim: s1_items (default), s2_actions or s1_oncreate (rows `hook.draw`, compared by shares through check_oncreate.py)")
    ap.add_argument("--rows", help="comma-separated tag prefixes: compare only the rows of these tags (add section_error to see sections that did not run)")
    ap.add_argument("--show", type=int, default=25, help="how many differences to print")
    args = ap.parse_args()
    global GOLDEN
    if args.probe == "s1_oncreate":
        sys.argv = [sys.argv[0]] + (["--ours", args.ours] if args.ours else []) + ["--show", str(args.show)]
        import check_oncreate
        check_oncreate.main()
    GOLDEN = os.path.join(REPO, ".local", "golden", "sim", args.probe)
    golden = args.golden or newest()
    if not golden:
        sys.exit("no valid stock run under " + GOLDEN + " (python3 tools/oracle/sim.py --script tests/oracle/items/s1_*.lua --id s1_items --bot)")
    other = args.ours or (os.path.join(newest(exclude=golden) or "", "out.jsonl"))
    if not os.path.isfile(other):
        sys.exit("nothing to compare with: give --ours FILE or make a second stock run")
    gold, ours = lines(os.path.join(golden, "out.jsonl") if os.path.isdir(golden) else golden), lines(other)
    if args.probe == "s1_snapshot":
        gold, ours = by_item(gold), by_item(ours)
    if args.rows:
        gold, ours = restrict(gold, args.rows), restrict(ours, args.rows)
    problems = compare(gold, ours)
    print(f"golden {golden}\nours   {other}\n{len(gold)} observations in the golden run, {len(ours)} in the other; {len(problems)} differences")
    for p in problems[: args.show]:
        print("  " + p)
    sys.exit(1 if problems else 0)


main()
