#!/usr/bin/env python3
"""Compare for the harness mods_load_baseline (HB-06, step 6.4; spec spec/mods/load-rules.md).

    python3 tools/parity/mods_load_baseline/compare.py --self-test [--dir DIR]
    python3 tools/parity/mods_load_baseline/compare.py [--engine FILE] [--dir DIR] [--show N]

Golden: the batches of tools/oracle/mods_load.py under .local/golden/mods_load/batches (one stock server start per batch of
mod ids; `snapshots.jsonl` holds the probe rows of tests/oracle/mods/probe_load.lua) and the table mods.tsv made by analyze.py.

--self-test (works today): checks that the reference reader of the rules (tests/oracle/misc/mod_ref.py, written from
spec/data/mods-layout.md) agrees with the stock server on the real Workshop mods: for every batch, the same enabled list in the
same order, and for every mod folder the same availability and the same version folder. Exit 0 = no difference.

Engine mode (BLOCKED until the Lua runtime and the mod manager exist, roadmap step 6.4): reads the engine's dump, one JSON line per
batch: {"batch": "b00", "active": [ids in order], "mods": {"<farm folder>": null | {"id": "..", "available": true,
"version_dir": ".."}}} for the same farm and the same Mods= list (meta.json of the batch), and compares exactly. Exit status:
0 no difference, 1 differences, 3 blocked (no engine dump). Standard library only.
"""
import argparse, json, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "misc"))
import mod_ref  # noqa: E402

DEFAULT_DIR = ROOT / ".local/golden/mods_load"
DEFAULT_ENGINE = ROOT / ".local/engine/mods_load.jsonl"
WORKSHOP = Path.home() / ".steam/steam/steamapps/workshop/content/108600"
ORACLE_MOD = "pzr_oracle"
BLOCKED = 3


def batches(base):
    """Yields (meta, mod rows keyed by farm folder, active list) of every batch that reached the end marker."""
    for d in sorted((base / "batches").iterdir()):
        meta_file = d / "meta.json"
        if not meta_file.exists() or not d.name.startswith("b") or d.name == "base0":
            continue
        meta = json.loads(meta_file.read_text())
        if meta["wait_result"] != "end-marker":
            continue
        rows = [json.loads(l)["text"] for l in (d / "snapshots.jsonl").read_text().splitlines() if '"kind":"out"' in l]
        mods, active = {}, []
        for t in rows:
            if t.startswith("MOD "):
                folder, _, rest = t[4:].partition(" | ")
                fields = dict(part.split("=", 1) for part in rest.replace(" | ", " ").split(" ") if "=" in part and "[" not in part)
                ident = rest.split("id=[", 1)[1].split("] name=[", 1)[0]
                mods[folder] = {"id": ident, "available": fields.get("available") == "true",
                                "version_dir": rest.split("versionDir=", 1)[1].split(" source=", 1)[0].rsplit("/", 1)[-1]}
            elif t.startswith("DIR "):
                mods[t[4:].rsplit(" -> ", 1)[0]] = None
            elif t.startswith("ACTIVE "):
                active = [i for i in t[7:].split(",") if i and i != ORACLE_MOD]
        yield meta, mods, active


def self_test(base, show):
    diffs, checked_mods, checked_batches = [], 0, 0
    for meta, mods, active in batches(base):
        with tempfile.TemporaryDirectory() as tmp:
            for farm, src in meta["farm"].items():
                (Path(tmp) / farm).symlink_to(WORKSHOP / src["item"] / "mods" / src["folder"])
            world = mod_ref.World(tmp, skip=(), dup=dup_choice(mods))
            expected = world.load_order(meta["ids"])
            checked_batches += 1
            if expected != active:
                diffs.append(f"{meta['label']}: enabled list differs: reference {expected} oracle {active}")
            for farm, game in mods.items():
                ref = world.by_dir.get(farm)
                checked_mods += 1
                if farm == ORACLE_MOD:
                    continue
                if game is None or ref is None:
                    if (game is None) != (ref is None):
                        diffs.append(f"{meta['label']} {farm}: invalid/valid disagrees (oracle {'nil' if game is None else 'mod'}, reference {'nil' if ref is None else 'mod'})")
                    continue
                if ref["id"] != game["id"]:
                    diffs.append(f"{meta['label']} {farm}: id reference {ref['id']!r} oracle {game['id']!r}")
                if ref["version_dir"] != game["version_dir"]:
                    diffs.append(f"{meta['label']} {farm}: version dir reference {ref['version_dir']} oracle {game['version_dir']}")
                if world.mods.get(ref["id"]) is ref and world.available(ref) != game["available"]:
                    diffs.append(f"{meta['label']} {farm}: available reference {world.available(ref)} oracle {game['available']}")
    print(f"self-test: {checked_batches} batches, {checked_mods} mod rows, {len(diffs)} differences")
    for d in diffs[:show]:
        print("  " + d)
    return 1 if diffs else 0


def dup_choice(mods):
    """The folder the game kept for a repeated id is the first folder in its table; the reference needs to be told."""
    seen, choice = {}, {}
    for folder, info in mods.items():
        if info is not None and info["id"] in seen and info["id"] not in choice:
            choice[info["id"]] = seen[info["id"]]
        if info is not None:
            seen.setdefault(info["id"], folder)
    return choice


def compare_engine(base, engine, show):
    if not engine.exists():
        print(f"BLOCKED: no engine dump at {engine} (needs the Lua runtime and mod manager, roadmap step 6.4)")
        return BLOCKED
    got = {}
    for line in engine.read_text().splitlines():
        if line.strip():
            row = json.loads(line)
            got[row["batch"]] = row
    diffs, checked = [], 0
    for meta, mods, active in batches(base):
        row = got.get(meta["label"])
        if row is None:
            diffs.append(f"{meta['label']}: no engine row")
            continue
        checked += 1
        if row["active"] != active:
            diffs.append(f"{meta['label']}: enabled list engine {row['active']} oracle {active}")
        for farm, game in mods.items():
            if farm == ORACLE_MOD:
                continue
            mine = row["mods"].get(farm)
            if mine != game:
                diffs.append(f"{meta['label']} {farm}: engine {mine} oracle {game}")
    print(f"compare: {checked} batches, {len(diffs)} differences")
    for d in diffs[:show]:
        print("  " + d)
    return 1 if diffs else 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--dir", type=Path, default=DEFAULT_DIR)
    ap.add_argument("--engine", type=Path, default=DEFAULT_ENGINE)
    ap.add_argument("--golden", type=Path, default=None, help="the golden run folder the runner chose (recorded, not read)")
    ap.add_argument("--show", type=int, default=20)
    args = ap.parse_args()
    sys.exit(self_test(args.dir, args.show) if args.self_test else compare_engine(args.dir, args.engine, args.show))


if __name__ == "__main__":
    main()
