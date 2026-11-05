#!/usr/bin/env python3
"""Check experiment E51 (spec map-extras B7): the buildings, rooms and cell counts of a `map_basements` run equal the
prediction of tools/oracle/pzmap_basement_world.py from the basement-free golden and the run's saved placement file.
Usage: check_b7.py BASE_RUN_DIR BASEMENTS_RUN_DIR      (the second holds map_basements.bin). Our own code."""
import json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmap
import pzmap_basements as pb
import pzmap_basement_world as bw


def read_lines(run, kinds):
    out = []
    for raw in open(Path(run) / "snapshots.jsonl"):
        d = json.loads(raw)
        if d.get("kind") in kinds:
            out.append(d)
    return out


def main():
    base, run = sys.argv[1], sys.argv[2]
    lines = read_lines(base, ("cell", "building", "room"))
    grid = bw.MetaGrid(lines)
    media = pzmap.install_media()
    basements, access = pb.load_stamps(media)
    placements, saved_buildings = pb.read_placement_file(Path(run) / "map_basements.bin")
    remaining = grid.place(placements, basements + access)
    created_ok = [[(n, l, [list(q) for q in rs]) for (n, l, rs) in b] for b in saved_buildings] == grid.created
    print("buildings created from the placements equal the saved building records:", created_ok)
    predicted = grid.lines()
    got = [d for d in read_lines(run, ("building", "room"))]
    for d in got:
        d.pop("scenario", None), d.pop("sample", None)
    diffs = 0
    print(f"placements {len(placements)}, buildings created {len(saved_buildings)}, not merged {len(remaining)}, "
          f"grid buildings predicted {len(grid.buildings)} dumped {sum(1 for d in got if d['kind'] == 'building')}")
    if len(predicted) != len(got):
        print(f"line count differs: predicted {len(predicted)} dumped {len(got)}")
    for i, (a, b) in enumerate(zip(predicted, got)):
        if a != b:
            diffs += 1
            if diffs <= 5:
                print("DIFF", i, "\n  predicted", json.dumps(a)[:400], "\n  dumped   ", json.dumps(b)[:400])
    cells_run = {(d["x"], d["y"]): (d["rooms"], d["buildings"]) for d in read_lines(run, ("cell",))}
    cell_diffs = [(c, v, cells_run.get(c)) for c, v in grid.cell_counts().items() if cells_run.get(c) != v]
    print(f"building and room line differences {diffs}; cell count differences {len(cell_diffs)} {cell_diffs[:5]}")
    return 1 if not created_ok or diffs or cell_diffs or len(predicted) != len(got) else 0


if __name__ == "__main__":
    sys.exit(main())
