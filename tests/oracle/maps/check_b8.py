#!/usr/bin/env python3
"""Check experiment E51 (spec map-extras B8): every chunk of a `map_basements` run (chunk line and square lines) equals
the prediction of tools/oracle/pzmap_basement_chunk.py (map files, object rules, then the stamps of the run's saved
placement file). Usage: check_b8.py BASE_RUN_DIR BASEMENTS_RUN_DIR [--limit N]. Our own code."""
import json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmap
import pzmap_dump as dump
import pzmap_basements as pb
import pzmap_basement_world as bw
import pzmap_basement_chunk as bc


def main():
    base, run = sys.argv[1], Path(sys.argv[2])
    limit = int(sys.argv[sys.argv.index("--limit") + 1]) if "--limit" in sys.argv else 10 ** 9
    lines = [json.loads(l) for l in open(Path(base) / "snapshots.jsonl")]
    grid = bw.MetaGrid([d for d in lines if d["kind"] in ("cell", "building", "room")])
    media = pzmap.install_media()
    basements, access = pb.load_stamps(media)
    placements, _ = pb.read_placement_file(run / "map_basements.bin")
    folders = [pzmap.MapFolder(media / "maps" / d) for d in pzmap.lot_directories(media / "maps", "Muldraugh, KY")]
    world = pzmap.World(folders)
    remaining = grid.place(placements, basements + access)
    room_at = bw.chunk_room_lists(grid, world, remaining)
    sprites = dump.Sprites(dump.latest_golden("tiles_dump"))
    files = bc.StampFiles(media)
    got, current = {}, None
    for raw in open(run / "snapshots.jsonl"):
        d = json.loads(raw)
        if d["kind"] == "chunk":
            current = (d["wx"], d["wy"])
            got[current] = [d]
        elif d["kind"] == "square" and current:
            got[current].append(d)
    bad_chunks = bad_squares = checked = stamped = 0
    shown = 0
    for (wx, wy), dumped in list(got.items())[:limit]:
        header = dumped[0]
        want = bc.chunk_lines(grid, world, sprites, files, placements, wx, wy, header["why"], room_at)
        checked += 1
        stamped += any(bc.chunk_overlaps(wx, wy, p) for p in placements)
        norm = [{k: v for k, v in x.items() if k not in ("scenario", "sample")} for x in dumped]
        if norm == want:
            continue
        bad_chunks += 1
        if shown < 6:
            shown += 1
            print("DIFF chunk", wx, wy, header["why"], "dumped lines", len(norm), "predicted", len(want))
            if norm[0] != want[0]:
                print("  chunk line dumped", norm[0], "\n              predicted", want[0])
            dm = {(x["x"], x["y"], x["z"]): x for x in norm[1:]}
            wm = {(x["x"], x["y"], x["z"]): x for x in want[1:]}
            for key in sorted(set(dm) | set(wm)):
                if dm.get(key) != wm.get(key):
                    bad_squares += 1
                    if bad_squares <= 6:
                        print("  square", key, "\n    dumped   ", json.dumps(dm.get(key))[:300], "\n    predicted", json.dumps(wm.get(key))[:300])
    print(f"chunks checked {checked}, overlapped by a placement {stamped}, differing chunks {bad_chunks}")
    return 1 if bad_chunks else 0


if __name__ == "__main__":
    sys.exit(main())
