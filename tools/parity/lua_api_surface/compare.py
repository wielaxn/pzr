#!/usr/bin/env python3
"""Compares the Lua-visible API surface of the engine with the stock server's (harness lua_api_surface; spec
spec/lua-api/surface.md; ledger rows lua.api.surface.001, lua.api.statics.001, lua.api.globalfunctions.001,
lua.api.events.001, lua.api.signatures.001).

    python3 tools/parity/lua_api_surface/compare.py --golden RUN_DIR [--engine FILE] [--signatures-golden RUN_DIR]
                                                    [--engine-signatures FILE] [--show N]
    python3 tools/parity/lua_api_surface/compare.py --self-test

The golden is the `api_dump` oracle run (names), plus optionally the `api_signatures` run (parameter lists of the
classes an instance could be had for). The engine writes JSON lines of the same kinds (README): `class`, `classtable`,
`global_function`, `event`, and for signatures `signatures`. Exit status 0: no difference. Exit status 3: the engine
output does not exist yet (the harness is blocked until pz-lua-api can list its surface). Python 3.11+, standard library.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
ENGINE = engine_out(ROOT) / "lua_api_surface.jsonl"
ENGINE_SIGNATURES = engine_out(ROOT) / "lua_api_signatures.jsonl"
GOLDEN_SIGNATURES = ROOT / ".local" / "golden" / "api_signatures"
BLOCKED = 3
# Facts of the pinned build the golden must show (a broken golden fails loudly instead of being compared).
EXPECTED_COUNTS = {"class": 1044, "classtable": 1182, "global_function": 850, "event": 267}


def read_lines(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]


def keyed(rows, kind, key):
    return {row[key]: row for row in rows if row.get("kind") == kind}


def latest_valid_run(folder):
    for run in sorted((p for p in Path(folder).glob("2*") if p.is_dir()), reverse=True):
        try:
            if json.loads((run / "meta.json").read_text()).get("valid") is True:
                return run
        except (OSError, ValueError):
            continue
    return None


def set_difference(label, want, got, out):
    for name in sorted(set(want) - set(got)):
        out.append(f"{label}: missing in engine: {name}")
    for name in sorted(set(got) - set(want)):
        out.append(f"{label}: extra in engine: {name}")


def compare_field(label, want_rows, got_rows, field, out):
    for name in sorted(set(want_rows) & set(got_rows)):
        want, got = want_rows[name].get(field), got_rows[name].get(field)
        if want != got:
            only_want = sorted(set(want or []) - set(got or []))[:3]
            only_got = sorted(set(got or []) - set(want or []))[:3]
            out.append(f"{label} {name}: {field} differ (want {len(want or [])}, got {len(got or [])}; "
                       f"only in golden {only_want}; only in engine {only_got})")


def compare_surface(golden, engine):
    out = []
    for kind, key in (("class", "class"), ("classtable", "path"), ("global_function", "name"), ("event", "name")):
        want, got = keyed(golden, kind, key), keyed(engine, kind, key)
        set_difference(kind, want, got, out)
        if kind == "class":
            compare_field("class", want, got, "methods", out)
            compare_field("class", want, got, "meta_keys", out)
        if kind == "classtable":
            compare_field("classtable", want, got, "members", out)
            compare_field("classtable", want, got, "class", out)
        if kind == "global_function":
            compare_field("global_function", want, got, "origin", out)
    return out


def agreement(golden, engine):
    """Lines saying how much of each kind agrees (present in both, and equal per compared field)."""
    fields = {"class": ("methods", "meta_keys"), "classtable": ("members", "class"), "global_function": ("origin",),
              "event": ()}
    keys = {"class": "class", "classtable": "path", "global_function": "name", "event": "name"}
    out = []
    for kind, names in fields.items():
        want, got = keyed(golden, kind, keys[kind]), keyed(engine, kind, keys[kind])
        both = sorted(set(want) & set(got))
        parts = [f"in engine {len(both)}/{len(want)}"]
        parts += [f"{f} equal {sum(1 for n in both if want[n].get(f) == got[n].get(f))}" for f in names]
        if names:
            exact = sum(1 for n in both if all(want[n].get(f) == got[n].get(f) for f in names))
            parts.append(f"all fields equal {exact}")
        parts.append(f"extra in engine {len(set(got) - set(want))}")
        out.append(f"agreement {kind}: " + ", ".join(parts))
    return out


def compare_signatures(golden, engine):
    out = []
    want, got = keyed(golden, "signatures", "class"), keyed(engine, "signatures", "class")
    set_difference("signatures", want, got, out)
    for name in sorted(set(want) & set(got)):
        wm = sorted((m["sig"], m["n"], tuple(m["p"])) for m in want[name]["methods"])
        gm = sorted((m["sig"], m["n"], tuple(m["p"])) for m in got[name]["methods"])
        if wm != gm:
            out.append(f"signatures {name}: methods differ (want {len(wm)}, got {len(gm)}; first {sorted(set(wm) ^ set(gm))[:1]})")
        if want[name]["fields"] != got[name]["fields"]:
            out.append(f"signatures {name}: fields differ")
    return out


def golden_problems(golden):
    counts = {kind: sum(1 for r in golden if r.get("kind") == kind) for kind in EXPECTED_COUNTS}
    return [f"golden has {counts[k]} {k} lines, expected {n}" for k, n in EXPECTED_COUNTS.items() if counts[k] != n]


def self_test(golden):
    assert not compare_surface(golden, golden), "golden differs from itself"
    assert all("extra in engine 0" in line for line in agreement(golden, golden)), "golden does not agree with itself"
    broken = json.loads(json.dumps(golden))
    victim = next(r for r in broken if r["kind"] == "class" and r["methods"])
    victim["methods"].pop()
    assert any("methods differ" in d for d in compare_surface(golden, broken)), "a removed method is not seen"
    assert any("missing in engine" in d for d in compare_surface(golden, [r for r in broken if r is not victim]))
    print("self-test ok")
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--golden", type=Path)
    ap.add_argument("--engine", type=Path, default=ENGINE)
    ap.add_argument("--signatures-golden", type=Path)
    ap.add_argument("--engine-signatures", type=Path, default=ENGINE_SIGNATURES)
    ap.add_argument("--show", type=int, default=20)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    golden_dir = args.golden or latest_valid_run(ROOT / ".local" / "golden" / "api_dump")
    if golden_dir is None:
        print("no valid api_dump golden run", file=sys.stderr)
        return 2
    golden = read_lines(golden_dir / "snapshots.jsonl")
    problems = golden_problems(golden)
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 2
    if args.self_test:
        return self_test(golden)
    if not args.engine.is_file():
        print(f"BLOCKED: {args.engine} does not exist; the engine cannot list its Lua-visible surface yet "
              f"(step 6.2, crate pz-lua-api)")
        return BLOCKED
    engine_rows = read_lines(args.engine)
    differences = compare_surface(golden, engine_rows)
    for line in agreement(golden, engine_rows):
        print(line)
    signatures_dir = args.signatures_golden or latest_valid_run(GOLDEN_SIGNATURES)
    if signatures_dir and args.engine_signatures.is_file():
        differences += compare_signatures(read_lines(signatures_dir / "snapshots.jsonl"), read_lines(args.engine_signatures))
    elif signatures_dir:
        print(f"deferred: signatures ({args.engine_signatures} missing)")
    print(f"{len(differences)} differences")
    for line in differences[: args.show]:
        print("  " + line)
    return 1 if differences else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
