#!/usr/bin/env python3
"""The doors a stock screenshot run shows open, one door-state listing per scene, for `vanilla_offscreen --door-states-dir`.

    python3 tests/oracle/render/scene_door_states.py RUN OUT_DIR [SCENE ...]

Our scene reader does not run the `acts` of a phase (a door opened or shut by the scene script), so the state of every door at the moment of the shot is read from the
stock's own listing of that shot instead: the doors (sprites `fixtures_doors_0N_M`) of `visibility.squares`, open when the listed sprite has the tile flag `open` in the
newest tiles_dump golden. One file `<scene>.tsv` per scene, the format of `check_door_open.py --states` (x y z placed listed open; the placed column repeats the listed one).
"""
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden"
DOOR = re.compile(r"(fixtures_doors_0\d_\d+):([\d.]+):([\d.]+)")


def open_sprites():
    """The names of the sprites that carry the tile flag `open`."""
    dumps = sorted(glob.glob(str(GOLDEN / "tiles_dump" / "*" / "snapshots.jsonl")))
    names = set()
    for line in Path(dumps[-1]).read_text().splitlines():
        entry = json.loads(line)
        if entry.get("kind") == "sprite" and "open" in entry["flags"]:
            names.add(entry["name"])
    return names


def run_folder(run):
    folder = GOLDEN / "screens" / run
    return folder if folder.exists() else GOLDEN / "screens" / "discarded" / run


def doors_of_listing(listing, is_open):
    rows = []
    for x, y, z, _, _, _, _, objects in listing["squares"]:
        for name in str(objects).split("|"):
            match = DOOR.match(name)
            if match:
                sprite = match.group(1)
                rows.append((x, y, z, sprite, sprite, int(sprite in is_open)))
    return rows


def main():
    run, out = sys.argv[1], Path(sys.argv[2])
    wanted = set(sys.argv[3:])
    out.mkdir(parents=True, exist_ok=True)
    is_open = open_sprites()
    for path in sorted(run_folder(run).glob("*.json")):
        if path.stem == "meta" or (wanted and path.stem not in wanted):
            continue
        listing = json.loads(path.read_text()).get("visibility")
        if not listing or "squares" not in listing:
            continue
        rows = doors_of_listing(listing, is_open)
        (out / f"{path.stem}.tsv").write_text("".join("\t".join(map(str, row)) + "\n" for row in rows))


if __name__ == "__main__":
    main()
