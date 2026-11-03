#!/usr/bin/env python3
"""Probe-battery agreement with the game per LuaJIT build (step 2.8), by group, plus flips against a base.

Usage: python3 -I probe_matrix.py <repo_root> <variant> [<variant> ...] [--flips] [--diff VARIANT]
A variant is the name of a vmprobe_<variant>.jsonl under .local/spikes/luajit-patches/; prefix it with "ll:" to
read one from the step 2.6 spike instead (.local/spikes/lua-load/, e.g. ll:all_surface = patched Lua 5.1 + shims).
Uses the grouping, the lenient comparison and the newest valid golden run of tools/oracle/luavm_compare.py.
--flips lists, for each variant after the first, the probes that start or stop matching relative to the first.
--diff V lists every probe where V differs from the game (game result / V result).
"""
import importlib.util, sys, tomllib
from pathlib import Path

args = [a for a in sys.argv[1:] if not a.startswith("--")]
diff_target = None
if "--diff" in sys.argv:
    diff_target = sys.argv[sys.argv.index("--diff") + 1]
    args = [a for a in args if a != diff_target]
root = Path(args[0])
spec = importlib.util.spec_from_file_location("lc", root / "tools/oracle/luavm_compare.py")
lc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lc)
cfg = tomllib.loads((root / ".local/config.toml").read_text())
run = lc.newest_run(Path(cfg["scratch"]["golden"]) / "luavm")
game = lc.load(run / "snapshots.jsonl")
names = [n for n in game if lc.group_of(n) != lc.HOST_GROUP]


def path_of(v):
    if v.startswith("ll:"):
        return root / f".local/spikes/lua-load/vmprobe_{v[3:]}.jsonl"
    return root / f".local/spikes/luajit-patches/vmprobe_{v}.jsonl"


variants = args[1:]
if diff_target and diff_target not in variants:
    variants.append(diff_target)
vm = {v: lc.load(path_of(v)) for v in variants}
groups = [g for g, _ in lc.GROUPS if g != lc.HOST_GROUP] + ["other"]
print(f"golden run {run.name}, {len(names)} comparable probes")
print("| group | probes | " + " | ".join(variants) + " |")
print("|---|---|" + "---|" * len(variants))
for g in groups:
    ns = [n for n in names if lc.group_of(n) == g]
    if ns:
        print(f"| {g} | {len(ns)} | " + " | ".join(str(sum(lc.same(game[n], v.get(n), True) for n in ns)) for v in vm.values()) + " |")
print(f"| **all, lenient** | {len(names)} | " + " | ".join(str(sum(lc.same(game[n], v.get(n), True) for n in names)) for v in vm.values()) + " |")
print(f"| all, strict | {len(names)} | " + " | ".join(str(sum(lc.same(game[n], v.get(n), False) for n in names)) for v in vm.values()) + " |")
if "--flips" in sys.argv:
    base = vm[variants[0]]
    for vname in variants[1:]:
        v = vm[vname]
        up = [n for n in names if lc.same(game[n], v.get(n), True) and not lc.same(game[n], base.get(n), True)]
        down = [n for n in names if not lc.same(game[n], v.get(n), True) and lc.same(game[n], base.get(n), True)]
        print(f"\n{vname} vs {variants[0]}: {len(up)} start matching, {len(down)} stop matching")
        for n in down:
            print("  stops matching:", n, "| game:", game[n][:70], "| now:", str(v.get(n))[:70])
if diff_target:
    v = vm[diff_target]
    print(f"\nprobes where {diff_target} differs from the game (lenient):")
    for n in names:
        if not lc.same(game[n], v.get(n), True):
            print(f"[{lc.group_of(n)}] {n}\n    game: {game[n][:110]}\n    {diff_target}: {str(v.get(n))[:110]}")
