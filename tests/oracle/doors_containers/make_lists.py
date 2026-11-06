#!/usr/bin/env python3
"""make_lists.py: reads the newest golden tiles_dump and writes the sprite lists the door, window, container and moveable probes read,
into .local/scratch/dc/: sprites_slim.jsonl, doorsprites.txt, windowsprites.txt, containersprites.txt, moveablesprites.txt. Local files only (game material)."""
import json, random
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / ".local" / "scratch" / "dc"
RUN = sorted((ROOT / ".local" / "golden" / "tiles_dump").glob("2026*"))[-1] / "snapshots.jsonl"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    rows = []
    with open(RUN) as f, open(OUT / "sprites_slim.jsonl", "w") as slim:
        for line in f:
            d = json.loads(line)
            if d.get("kind") != "sprite":
                continue
            r = {"name": d["name"], "type": d["values"].get("getType"), "props": dict((k, v) for k, v in d["props"]), "flags": d.get("flags")}
            rows.append(r)
            slim.write(json.dumps(r) + "\n")
    doors = [r for r in rows if r["type"] in ("o:doorN", "o:doorW")]
    (OUT / "doorsprites.txt").write_text("".join(f"{r['name']} {'N' if r['type'] == 'o:doorN' else 'W'}\n" for r in doors))
    wins = [r for r in rows if ("WindowN" in (r["flags"] or []) or "WindowW" in (r["flags"] or [])) and r["type"] != "o:wall"]
    wins += [r for r in rows if r["name"].startswith("fixtures_windows_01_") and r["type"] == "o:wall"]
    (OUT / "windowsprites.txt").write_text("".join(f"{r['name']} {'N' if 'WindowN' in (r['flags'] or []) else 'W'}\n" for r in wins))
    (OUT / "containersprites.txt").write_text("".join(f"{r['name']}\n" for r in rows if "container" in r["props"]))
    random.seed(7)
    seen, pick = set(), []
    for r in rows:
        if "IsMoveAble" in r["props"]:
            key = (r["props"].get("GroupName"), r["props"].get("CustomName"))
            if key not in seen:
                seen.add(key)
                pick.append(r["name"])
    random.shuffle(pick)
    (OUT / "moveablesprites.txt").write_text("\n".join(pick[:700]) + "\n")
    print(len(rows), len(doors), len(wins), len(pick))


if __name__ == "__main__":
    main()
