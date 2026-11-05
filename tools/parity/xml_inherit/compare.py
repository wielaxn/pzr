#!/usr/bin/env python3
"""Comparison of the engine's XML inheritance (`x_include`, `x_extends`, `x_name`) with the reference tool
tools/oracle/pzxml_inherit.py and with the stock server's streets (harness xml_inherit; spec anim-sets X1 to X5).

    python3 tools/parity/xml_inherit/compare.py [--engine FILE] [--show N]
    python3 tools/parity/xml_inherit/compare.py --self-test

For every XML file of the trees the engine probe read (the install's animation sets and action groups, the four street files of
experiment E55, and 600 random plus 17 broken cases written by make_cases.py), the resolved tree must equal the reference
tool's: tags, attributes in order, the text of elements without children, children. A file the reference cannot resolve (a
missing or malformed file, a ring) must be an error in the engine too, and the other way round. The E55 street file is also
compared with the stock server: the Nav zones it made from the resolved streets (golden run, below) equal the engine's streets by
the rule of spec map-extras N2. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzxml_inherit as reference  # noqa: E402

ENGINE = ROOT / ".local" / "engine" / "xml_inherit.jsonl"
CASES = ROOT / ".local" / "engine" / "xml_inherit_cases"
CONFIG = ROOT / ".local" / "config.toml"
E55_RUN = ROOT / ".local" / "golden" / "explore" / "20261104T042833Z-9ad198"
INSTALL_TREES = {"animsets": "media/AnimSets", "actiongroups": "media/actiongroups"}
EXPECTED_FILES = {"animsets": 2973, "actiongroups": 3258, "cases/e55": 4, "cases/gen": 1537}
RECURSION_LIMIT = 5000


def install_root():
    for line in CONFIG.read_text().splitlines():
        if line.startswith("oracle"):
            return Path(line.split("=", 1)[1].strip().strip('"'))
    raise SystemExit("no [install] oracle in .local/config.toml")


def canonical(elem):
    """The same shape the probe writes: [tag, [[name, value]...], text of a childless element, [children]]."""
    children = [canonical(c) for c in elem]
    text = (elem.text or "").strip() if not children else ""
    return [elem.tag, [[k, v] for k, v in elem.attrib.items()], text, children]


def reference_result(path):
    """canonical tree, or the string 'error'."""
    try:
        return canonical(reference.parse(path))
    except (ET.ParseError, OSError, RecursionError, ValueError):
        return "error"


def first_difference(want, got, where="root"):
    if want[0] != got[0]:
        return f"{where}: tag {want[0]!r} vs {got[0]!r}"
    if want[1] != got[1]:
        return f"{where}/{want[0]}: attributes {want[1]} vs {got[1]}"
    if want[2] != got[2]:
        return f"{where}/{want[0]}: text {want[2]!r} vs {got[2]!r}"
    if len(want[3]) != len(got[3]):
        return f"{where}/{want[0]}: {len(want[3])} children vs {len(got[3])}"
    for i, (w, g) in enumerate(zip(want[3], got[3])):
        if w != g:
            return first_difference(w, g, f"{where}/{want[0]}[{i}]")
    return f"{where}: equal"


def tree_folder(name, install):
    if name in INSTALL_TREES:
        return install / INSTALL_TREES[name]
    return CASES / name.split("/", 1)[1]


def compare_trees(rows, install, show=5):
    problems, counts = [], {}
    by_tree = {}
    for row in rows:
        by_tree.setdefault(row["tree"], []).append(row)
    for name, expected in EXPECTED_FILES.items():
        got = by_tree.get(name, [])
        if len(got) != expected:
            problems.append(f"{name}: the engine read {len(got)} files, expected {expected}")
    for name, tree_rows in sorted(by_tree.items()):
        folder = tree_folder(name, install)
        equal = errors = 0
        bad = []
        for row in tree_rows:
            want = reference_result(folder / row["file"])
            got = "error" if "error" in row else row["root"]
            if want == got:
                equal += 1
                errors += want == "error"
            else:
                bad.append((row["file"], want, got))
        counts[name] = (len(tree_rows), equal, errors)
        print(f"{name}: {len(tree_rows)} files, {equal} equal ({errors} of them errors in both)")
        for file, want, got in bad[:show]:
            if want == "error" or got == "error":
                problems.append(f"{name}/{file}: reference {'error' if want == 'error' else 'resolves'}, engine {'error' if got == 'error' else 'resolves'}")
            else:
                problems.append(f"{name}/{file}: {first_difference(want, got)}")
        if len(bad) > show:
            problems.append(f"{name}: {len(bad) - show} more files differ")
    if counts.get("cases/gen", (0, 0, 0))[2] < 10:
        problems.append("cases/gen: fewer than 10 error cases were exercised")
    return problems


def streets_of(root):
    """[(width, x1, y1, x2, y2)] from a canonical <streets> tree, as the check of experiment E55 reads them."""
    streets = []
    for tag, attrs, _text, children in root[3]:
        if tag != "street":
            continue
        attr = dict(attrs)
        points = [dict(c[1]) for child in children if child[0] == "points" for c in child[3] if c[0] == "point"]
        streets.append((int(attr.get("width", "5")), float(points[0]["x"]), float(points[0]["y"]), float(points[-1]["x"]), float(points[-1]["y"])))
    return streets


def zones_of(streets):
    """The Nav zone each street makes (map-extras N2): x, y, width, height of an east-west street."""
    return [(int(x1), int(y1) - width // 2, int(x2 - x1), width) for width, x1, y1, x2, _ in streets]


def golden_zones(run):
    zones = []
    for raw in (run / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            _name, x, y, w, h = row["text"].split("|")
            zones.append((int(x), int(y), int(w), int(h)))
    return zones


def compare_stock_zones(rows, run=E55_RUN):
    found = [r for r in rows if r["tree"] == "cases/e55" and r["file"] == "streets.xml" and "root" in r]
    if not found:
        return ["cases/e55/streets.xml was not resolved by the engine"]
    want = zones_of(streets_of(found[0]["root"]))
    got = golden_zones(run)
    print(f"stock server: {len(got)} Nav zones, engine streets give {len(want)}: {want}")
    # The stock zones list also holds zones of other folders that lie in the box; ours come first.
    if got[: len(want)] != want or len(want) != 5:
        return [f"the Nav zones of the stock server {got} do not start with the engine's streets {want}"]
    return []


def self_test():
    a = ["r", [["p", "1"]], "", [["a", [], "t", []], ["b", [], "", []]]]
    assert first_difference(a, a).endswith("equal")
    b = json.loads(json.dumps(a))
    b[3][0][2] = "u"
    assert "text" in first_difference(a, b)
    b = json.loads(json.dumps(a))
    b[1] = [["p", "2"]]
    assert "attributes" in first_difference(a, b)
    assert "children" in first_difference(a, ["r", [["p", "1"]], "", []])
    street = ["streets", [], "", [["street", [["width", "7"]], "", [["points", [], "", [["point", [["x", "1100"], ["y", "7200"]], "", []],
                                                                                   ["point", [["x", "1160"], ["y", "7200"]], "", []]]]]]]]
    assert zones_of(streets_of(street)) == [(1100, 7200 - 3, 60, 7)]
    print("self-test OK: tree differences are located; streets become the Nav zones of spec N2")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", type=Path, default=ENGINE)
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    sys.setrecursionlimit(RECURSION_LIMIT)
    rows = [json.loads(t) for t in args.engine.read_text().splitlines() if t.strip()]
    problems = compare_trees(rows, install_root(), args.show) + compare_stock_zones(rows)
    for p in problems:
        print("PROBLEM", p)
    print("PASS" if not problems else "FAIL")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
