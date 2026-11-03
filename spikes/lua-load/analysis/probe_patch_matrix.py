#!/usr/bin/env python3
"""Per-patch effect on the 770-probe battery: agreement with the game, by group, for each spike build.

Usage: python3 -I probe_patch_matrix.py <repo_root> <variant> [<variant> ...]
Variants are names of vmprobe_<variant>.jsonl files under .local/spikes/lua-load/. Uses the grouping and the
lenient comparison of tools/oracle/luavm_compare.py and its newest valid golden run. Prints a Markdown table and,
for each variant after the first, the probes that flip (to match / to mismatch) relative to the first.
"""
import importlib.util, json, sys, tomllib
from pathlib import Path

root = Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("lc", root / "tools/oracle/luavm_compare.py")
lc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lc)
cfg = tomllib.loads((root / ".local/config.toml").read_text())
run = lc.newest_run(Path(cfg["scratch"]["golden"]) / "luavm")
game = lc.load(run / "snapshots.jsonl")
names = [n for n in game if lc.group_of(n) != lc.HOST_GROUP]
variants = sys.argv[2:]
vm = {v: lc.load(root / f".local/spikes/lua-load/vmprobe_{v}.jsonl") for v in variants}
groups = [g for g, _ in lc.GROUPS if g != lc.HOST_GROUP] + ["other"]
print("| group | probes | " + " | ".join(variants) + " |")
print("|---|---|" + "---|" * len(variants))
for g in groups:
    ns = [n for n in names if lc.group_of(n) == g]
    if ns:
        print(f"| {g} | {len(ns)} | " + " | ".join(str(sum(lc.same(game[n], v.get(n), True) for n in ns)) for v in vm.values()) + " |")
print(f"| all (lenient) | {len(names)} | " + " | ".join(str(sum(lc.same(game[n], v.get(n), True) for n in names)) for v in vm.values()) + " |")
print(f"| all (strict) | {len(names)} | " + " | ".join(str(sum(lc.same(game[n], v.get(n), False) for n in names)) for v in vm.values()) + " |")
base = vm[variants[0]]
for vname in variants[1:]:
    v = vm[vname]
    up = [n for n in names if lc.same(game[n], v.get(n), True) and not lc.same(game[n], base.get(n), True)]
    down = [n for n in names if not lc.same(game[n], v.get(n), True) and lc.same(game[n], base.get(n), True)]
    print(f"\n{vname} vs {variants[0]}: {len(up)} probes start matching, {len(down)} stop matching")
    for n in down:
        print("  stops matching:", n, "| game:", game[n][:60], "| now:", str(v.get(n))[:60])
