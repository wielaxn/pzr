#!/usr/bin/env python3
"""Compares the Lua globals the engine has after booting the shipped Lua with the stock server's (harness
lua_boot_globals; spec spec/lua-api/boot-globals.md; ledger rows lua.boot.globals.001, lua.boot.callbacks.001).

    python3 tools/parity/lua_boot_globals/compare.py --golden RUN_DIR [--engine FILE] [--show N] [--expected FILE]
    python3 tools/parity/lua_boot_globals/compare.py --self-test

The golden is the `lua_globals` oracle run: one `global` line per global name (type, number of entries for a table,
class for a class table), one `callback` line per function name that data scripts name (whether it resolves to a
function), and one `nonstring_key` line per global whose key is not text. The engine writes the same lines
(README). Exit status 0: no difference. Exit status 3: no engine output yet (blocked until pz-lua boots the shipped
Lua). Python 3.11+, standard library only.

`--expected FILE` names a local file (kept under `.local/`, never committed) that lists differences which wait for work
that is not done yet. One line each: `<kind> <name> | <reason, starting with "until">`; `#` starts a comment; the key of
a difference is its first two words (`global ISAddCompost`, or `nonstring_key`). A listed difference is excused and
counted: the run prints how many it excused, grouped by reason, so the number cannot hide. A listed entry that no longer
differs is stale and fails the run, so the list can only shrink. Without the file nothing is excused.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
ENGINE = engine_out(ROOT) / "lua_boot_globals.jsonl"
BLOCKED = 3
EXPECTED = {"global": 2333, "callback": 328, "nonstring_key": 1}
# The engine may differ from the stock server in the table sizes that the stock server fills at run time from
# its own state; none are known yet, so the list is empty and every size is compared.
SIZE_NOT_COMPARED = frozenset()


def read_lines(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]


def by_name(rows, kind):
    return {r["name"]: r for r in rows if r.get("kind") == kind}


def compare(golden, engine):
    out = []
    for kind, fields in (("global", ("type", "size", "class")), ("callback", ("type",))):
        want, got = by_name(golden, kind), by_name(engine, kind)
        for name in sorted(set(want) - set(got)):
            out.append(f"{kind} {name}: missing in engine (golden type {want[name]['type']})")
        for name in sorted(set(got) - set(want)):
            out.append(f"{kind} {name}: extra in engine (type {got[name]['type']})")
        for name in sorted(set(want) & set(got)):
            for field in fields:
                if field == "size" and name in SIZE_NOT_COMPARED:
                    continue
                if want[name].get(field) != got[name].get(field):
                    out.append(f"{kind} {name}: {field} golden {want[name].get(field)!r} engine {got[name].get(field)!r}")
    want_odd = sorted(r["key_value_types"] for r in golden if r.get("kind") == "nonstring_key")
    got_odd = sorted(r["key_value_types"] for r in engine if r.get("kind") == "nonstring_key")
    if want_odd != got_odd:
        out.append(f"nonstring_key: golden {want_odd} engine {got_odd}")
    return out


def difference_key(line):
    """The first two words of a difference line, without the colon: `global ISAddCompost`; `nonstring_key` alone."""
    words = line.split()
    return " ".join(w.rstrip(":") for w in words[:2]) if words[0] != "nonstring_key:" else "nonstring_key"


def read_expected(path):
    """{key: reason} from an expected file; an empty dict when the file does not exist."""
    expected = {}
    if path is None or not Path(path).is_file():
        return expected
    for number, raw in enumerate(Path(path).read_text().splitlines(), 1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        key, bar, reason = (part.strip() for part in line.partition("|"))
        if not bar or not reason.startswith("until"):
            raise ValueError(f"{path}:{number}: expected `<kind> <name> | until <what>`, got {raw!r}")
        expected[key] = reason
    return expected


def split_expected(differences, expected):
    """(unexcused differences, excused differences with their reasons, stale expected keys)."""
    unexcused, excused = [], []
    seen = set()
    for line in differences:
        key = difference_key(line)
        if key in expected:
            excused.append((line, expected[key]))
            seen.add(key)
        else:
            unexcused.append(line)
    return unexcused, excused, sorted(set(expected) - seen)


def agreement(golden, engine):
    """Lines saying how much agrees: names present in both, and equal type, size and class (callbacks: type)."""
    out = []
    for kind, fields in (("global", ("type", "size", "class")), ("callback", ("type",))):
        want, got = by_name(golden, kind), by_name(engine, kind)
        both = sorted(set(want) & set(got))
        parts = [f"in engine {len(both)}/{len(want)}"]
        parts += [f"{f} equal {sum(1 for n in both if want[n].get(f) == got[n].get(f))}" for f in fields]
        exact = sum(1 for n in both if all(want[n].get(f) == got[n].get(f) for f in fields))
        parts += [f"all fields equal {exact}", f"extra in engine {len(set(got) - set(want))}"]
        out.append(f"agreement {kind}: " + ", ".join(parts))
    return out


def latest_valid_run(folder):
    for run in sorted((p for p in Path(folder).glob("2*") if p.is_dir()), reverse=True):
        try:
            if json.loads((run / "meta.json").read_text()).get("valid") is True:
                return run
        except (OSError, ValueError):
            continue
    return None


def golden_problems(golden):
    counts = {k: sum(1 for r in golden if r.get("kind") == k) for k in EXPECTED}
    return [f"golden has {counts[k]} {k} lines, expected {n}" for k, n in EXPECTED.items() if counts[k] != n]


def self_test(golden):
    assert not compare(golden, golden), "golden differs from itself"
    assert all("extra in engine 0" in line for line in agreement(golden, golden)), "golden does not agree with itself"
    broken = json.loads(json.dumps(golden))
    table = next(r for r in broken if r["kind"] == "global" and r["type"] == "table")
    table["size"] = str(int(table["size"]) + 1)
    broken.remove(next(r for r in broken if r["kind"] == "global" and r["type"] == "function"))
    found = compare(golden, broken)
    assert any("size golden" in d for d in found) and any("missing in engine" in d for d in found), found
    shown = ["global A: size golden '1' engine '2'", "nonstring_key: golden ['x'] engine []", "global B: missing in engine (golden type table)"]
    assert [difference_key(line) for line in shown] == ["global A", "nonstring_key", "global B"]
    unexcused, excused, stale = split_expected(shown, {"global A": "until x", "global C": "until y"})
    assert unexcused == shown[1:] and [line for line, _ in excused] == shown[:1] and stale == ["global C"]
    print("self-test ok")
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--golden", type=Path)
    ap.add_argument("--engine", type=Path, default=ENGINE)
    ap.add_argument("--show", type=int, default=20)
    ap.add_argument("--expected", type=Path, help="local file of differences that wait for later work (see the top)")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    golden_dir = args.golden or latest_valid_run(ROOT / ".local" / "golden" / "lua_globals")
    if golden_dir is None:
        print("no valid lua_globals golden run", file=sys.stderr)
        return 2
    golden = read_lines(golden_dir / "snapshots.jsonl")
    problems = golden_problems(golden)
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 2
    if args.self_test:
        return self_test(golden)
    if not args.engine.is_file():
        print(f"BLOCKED: {args.engine} does not exist; the engine cannot boot the shipped Lua and list its globals yet "
              f"(step 6.3, crate pz-lua)")
        return BLOCKED
    engine_rows = read_lines(args.engine)
    differences = compare(golden, engine_rows)
    for line in agreement(golden, engine_rows):
        print(line)
    try:
        expected = read_expected(args.expected)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    unexcused, excused, stale = split_expected(differences, expected)
    if args.expected is not None and not expected:
        print(f"note: no expected differences read from {args.expected}")
    print(f"{len(unexcused)} differences" + (f" (and {len(excused)} excused as expected, see below)" if excused else ""))
    for line in unexcused[: args.show]:
        print("  " + line)
    if excused:
        reasons = {}
        for _line, reason in excused:
            reasons[reason] = reasons.get(reason, 0) + 1
        print(f"EXCUSED {len(excused)} of {len(differences)} differences as expected (file {args.expected}):")
        for reason, count in sorted(reasons.items(), key=lambda item: -item[1]):
            print(f"  {count:3d} {reason}")
    for key in stale:
        print(f"  stale expected entry (no longer differs, remove it): {key}")
    return 1 if unexcused or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
