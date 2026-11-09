#!/usr/bin/env python3
"""Server cell loading around a player (spec/protocol/replication.md R1.8, R11.5): packet 39 (loaded map cells) at connect and after a jump, and
how long the server keeps the cell of the old place loaded after the only player has gone 200 tiles away.

    python3 tools/oracle/mp_cells.py [--port 27760]

Debug mode server (the 200 tile jump is not checked). Results: .local/golden/multiplayer/replication/cells-<run id>.jsonl.
"""
import argparse
import json
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402
from mp_run import MpRun  # noqa: E402

OUT = ROOT / ".local" / "golden" / "multiplayer" / "replication"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27760)
    a = ap.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    with MpRun(a.port, debug=True) as run:
        f = open(OUT / f"cells-{run.run_id}.jsonl", "w")

        def emit(kind, **kw):
            f.write(json.dumps({"kind": kind, **kw}) + "\n")
            f.flush()
            print(kind, json.dumps(kw)[:400], flush=True)

        A = run.bot("ann")
        x0, y0 = int(A.x), int(A.y)
        m39 = [(round(ts, 2), P.decode_body("s2c", 39, b)[0]) for ts, t, b in run.taps["ann"] if t == 39]
        emit("cells_at_connect", position=(x0, y0), packets=[{"t": t, **{k: v for k, v in d.items() if k != "loaded"}, "width": d["grid_width"],
                                                              "loaded_flags": "".join("1" if v else "0" for v in d["loaded"])} for t, d in m39])
        probe = "local sq=getCell():getGridSquare(%d,%d,0) emit(sq and 'loaded' or 'nil')"
        emit("probe_before", home=run.lua(probe % (x0, y0)), far=run.lua(probe % (x0 + 200, y0)))
        t0 = time.time()
        A._set_position(x0 + 200, y0, 0)
        A.send_player_update()
        A.want_chunks_around(A.x, A.y)
        samples = []
        for k in range(40):
            time.sleep(3)
            samples.append((round(time.time() - t0, 1), run.lua(probe % (x0, y0))[0], run.lua(probe % (x0 + 200, y0))[0]))
        emit("after_jump_samples", samples=samples)
        m39b = [(round(ts - t0, 2), P.decode_body("s2c", 39, b)[0]) for ts, t, b in run.taps["ann"] if t == 39 and ts >= t0]
        emit("cells_after_jump", packets=[{"t": t, "center": (d["center_x"], d["center_y"]), "width": d["grid_width"],
                                           "loaded_flags": "".join("1" if v else "0" for v in d["loaded"])} for t, d in m39b])
        f.close()


if __name__ == "__main__":
    main()
