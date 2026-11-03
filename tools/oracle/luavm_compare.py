#!/usr/bin/env python3
"""Compare the game VM probe run (scenario luavm) with the spike's Lua 5.1 and LuaJIT results.

Usage: python3 tools/oracle/luavm_compare.py [--run RUN_DIR] [--full] [--out FILE]
Reads the newest valid .local/golden/luavm/<run>/snapshots.jsonl and .local/spikes/lua-load/vmprobe_{lua51,luajit}.jsonl
(made by `lua-load-spike --probe-only`). Prints counts per probe group and the probes where the variants differ
from the game. --out writes the full per-probe table as TSV. Standard library only. Output holds probe names and
observed results of our own snippets; nothing from the game's files.
"""
import argparse, json, re, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GROUPS = [
    ("number to string", r"^(tostring\((?!nil|true|\))|concat |number type|0/0 ~=|math\.huge ==|1/-0|2\^53\+1 ==|2147483647\+1 ==|2\^1024|"
                         r"1e308|5 % 0|-5 % 0|math\.floor\(1e18\)|3 % 2\.5|integer for|float for|for loop|for with|"
                         r"tostring\(literal)"),
    ("string to number, coercion", r"^(tonumber|'|1 < '2'|nil \+ 1|\{\} \.\.|nil \.\.|#nil|-'2'|2\^'3')"),
    ("format and tostring", r"^(format|tostring|concat table|concat with|table\.concat)"),
    ("table iteration order", r"^(pairs|next|ipairs)"),
    ("table length, insert, remove, select, unpack", r"^(#|table\.(getn|maxn|insert|remove|foreach|pack|unpack)|select|unpack|\{\.\.\.\}|rawlen)"),
    ("table.sort", r"^table\.sort"),
    ("string library and patterns", r"^(find|match|gsub|gmatch|string\.|getmetatable\(''\)|string |tostring\(12\))"),
    ("math", r"^math\."),
    ("globals and libraries", r"^(type\(|_VERSION|_G|getfenv|setfenv|libs:|bit|collectgarbage|os\.|io\.)"),
    ("require and shipped modules", r"^(require|shipped)"),
    ("syntax", r"^(syntax|value):"),
    ("metatables", r"^(__|rawequal|getmetatable of|setmetatable|nan as|nil as|float key|string key|negative zero)"),
    ("errors, coroutines, closures, load", r"^(error|pcall|xpcall|assert|call nil|index |arith|compare|concat boolean|stack|deep|tail|coroutine|yield|closure|vararg|loadstring|load |dofile|print|string key iter)"),
]


def group_of(name):
    for g, pat in GROUPS:
        if re.search(pat, name):
            return g
    return "other"


def same(a, b, lenient):
    """Exact equality; with lenient, two errors also count as the same (their texts always differ by VM)."""
    return a == b or (lenient and a is not None and b is not None and a.startswith("error:") and b.startswith("error:"))


def load(path):
    out = {}
    for line in Path(path).read_text().splitlines():
        r = json.loads(line)
        if r.get("kind") == "probe":
            out[r["name"]] = r["result"]
    return out


def newest_run(base):
    runs = sorted(p for p in base.iterdir() if p.is_dir() and p.name != "discarded" and (p / "snapshots.jsonl").exists())
    if not runs:
        sys.exit(f"no valid luavm run under {base}")
    return runs[-1]


VARIANTS = [("lua51", "vmprobe_lua51.jsonl"), ("luajit", "vmprobe_luajit.jsonl"),
            ("lua51+stdlib", "vmprobe_lua51_stdlib.jsonl"), ("luajit+stdlib", "vmprobe_luajit_stdlib.jsonl")]
# Probes that depend on files only the game server has (the spike has no game loader), so they are not VM evidence.
HOST_GROUP = "require and shipped modules"


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--run", help="golden run directory (default: newest valid)")
    ap.add_argument("--out", help="write the full table as TSV")
    ap.add_argument("--full", action="store_true", help="list every probe where a variant differs from the game")
    args = ap.parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    run = Path(args.run) if args.run else newest_run(Path(cfg["scratch"]["golden"]) / "luavm")
    spike = ROOT / ".local" / "spikes" / "lua-load"
    game = load(run / "snapshots.jsonl")
    vm = {n: load(spike / f) for n, f in VARIANTS if (spike / f).exists()}
    print(f"run {run.name}: game {len(game)} probes; " + ", ".join(f"{n} {len(v)}" for n, v in vm.items()))
    names = [n for n in game if group_of(n) != HOST_GROUP]
    print(f"{len(names)} comparable probes ({len(game) - len(names)} host-dependent probes left out)")
    groups = [g for g, _ in GROUPS if g != HOST_GROUP] + ["other"]
    for lenient in (False, True):
        print("\n" + ("Lenient (two errors count as equal)" if lenient else "Strict (exact result text)"))
        print("| group | probes | " + " | ".join(vm) + " |")
        print("|---|---|" + "---|" * len(vm))
        for g in groups:
            ns = [n for n in names if group_of(n) == g]
            if ns:
                print(f"| {g} | {len(ns)} | " + " | ".join(
                    str(sum(same(game[n], v.get(n), lenient) for n in ns)) for v in vm.values()) + " |")
        print(f"| all | {len(names)} | " + " | ".join(
            str(sum(same(game[n], v.get(n), lenient) for n in names)) for v in vm.values()) + " |")
    a, b = vm["lua51"], vm["luajit"]
    only51 = [n for n in names if same(game[n], a.get(n), True) and not same(game[n], b.get(n), True)]
    onlyjit = [n for n in names if same(game[n], b.get(n), True) and not same(game[n], a.get(n), True)]
    neither = [n for n in names if not same(game[n], a.get(n), True) and not same(game[n], b.get(n), True)]
    print(f"\nlenient: only lua51 matches {len(only51)}, only luajit matches {len(onlyjit)}, neither {len(neither)}")
    if args.full:
        for n in names:
            if not all(same(game[n], v.get(n), False) for v in vm.values()):
                print(f"\n[{group_of(n)}] {n}\n  game  : {game[n]}")
                for vn, v in vm.items():
                    print(f"  {vn:13}: {v.get(n)}  {'=' if same(game[n], v.get(n), False) else ''}")
    if args.out:
        with open(args.out, "w") as f:
            f.write("group\tprobe\tgame\t" + "\t".join(vm) + "\t" + "\t".join(f"{n}_match" for n in vm) + "\n")
            for n in game:
                cells = [group_of(n), n, game[n]] + [str(v.get(n)) for v in vm.values()]
                cells = [c.replace("\t", "\\t").replace("\n", "\\n").replace("\r", "\\r") for c in cells]
                flags = [str(int(same(game[n], v.get(n), False))) for v in vm.values()]
                f.write("\t".join(cells + flags) + "\n")


if __name__ == "__main__":
    main()
