#!/usr/bin/env python3
"""Check experiment E52 (spec map-extras B6): the placement file of a `map_basements` run with the scratch mod
zzpzrbase equals the prediction of tools/oracle/pzmap_basements.py for the stock locations plus the mod's, and show
what each test location got. Usage: check_e52.py RUN_DIR [LOCATIONS_JSON]. Then run check_b7.py and check_b8.py on
the same run. Our own code."""
import json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap
import pzmap_basements as pb


def main():
    run = Path(sys.argv[1])
    tests = json.loads(Path(sys.argv[2] if len(sys.argv) > 2 else ROOT / ".local/scratch/map_mods/zzpzrbase_locations.json").read_text())
    media = pzmap.install_media()
    basements, access = pb.load_stamps(media)
    stock = pb.basement_locations(media)
    extra = []
    for t in [t for t in tests if t["form"] == "table"] + [t for t in tests if t["form"] == "zone"]:
        extra.append(dict(x=t["x"], y=t["y"], z=t["z"] or 0, w=t["w"], h=t["h"], sx=t["sx"], sy=t["sy"], north=t["north"],
                          access=t["access"], choices=t["choices"], note=t["note"]))
    seed = pb.read_world_seed(run / "map_worldgen.bin")
    placements, _ = pb.read_placement_file(run / "map_basements.bin")
    want = pb.predict_placements(seed, basements, access, stock + extra)
    print(f"seed {seed!r}: saved {len(placements)} placements, predicted {len(want)}")
    ok = placements == want
    tail = placements[785:] if len(placements) > 785 else []
    print("placement file equals the prediction:", ok)
    if not ok:
        first = next((i for i, (a, b) in enumerate(zip(placements, want)) if a != b), min(len(placements), len(want)))
        print("first difference at", first, "saved", placements[first:first + 2], "predicted", want[first:first + 2])
    print("placements added by the test locations:")
    for p in tail:
        print("  ", p)
    for t in extra:
        got = [p for p in placements if (p[0], p[1]) != (None, None)]
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
